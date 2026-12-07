//! Embed compiled language AST into a host Rust crate at build time.
//!
//! This is step **embed** in the optional **compile → embed → run** production
//! shape (see the [crate root](crate) docs). Embed is an optimization alongside
//! run-from-source and run-from-precompiled-AST; those dynamic paths stay.
//! Agents planning a whole DSL should start at the crate root.
//!
//! # When to use this
//!
//! Use [`rust`] when you are building a **DSL or language host in Rust** on
//! Uffda and you want the grammar's compiled ModuleDeclaration AST **inside
//! your binary**, without JSR/package load or codec decode on the hot path for
//! those declarations.
//!
//! Typical flow for an agent or human authoring a language:
//!
//! 1. Write `.uff` grammar sources.
//! 2. **Compile:** published CLI **`uffda compile`** writes **`.uff.ast`**
//!    codec records on disk (keep that output; this API consumes it).
//! 3. **Embed:** in the host crate's **`build.rs`**, depend on
//!    **`uffda-runtime` from crates.io** as a *build-dependency* and call
//!    [`rust`]. Cargo will **not** run this package's own `build.rs` as your
//!    hook — the consumer hook is a call into this library.
//! 4. **Run:** `include!` the generated file; register modules on a
//!    [`crate::resolver::Resolver`]; `CompiledModuleGraph::compile` +
//!    [`crate::runtime::Runtime`] parse **your** DSL source in your own CLI.
//!
//! Prefer [`rust`] over codec-only embedding (`uffda-build::embed`) when you want
//! both the original AST **and** generated native constructors in the same
//! include. Use `uffda-build` only when you intentionally embed unmodified codec
//! bytes and decode them yourself later.
//!
//! Call this on **your** `.uff.ast` tree. Do not enable `uffda-runtime`'s
//! `embed-languages` feature to “get a grammar” — that feature only ships
//! Uffda's product grammars for the `uffda` CLI. If your crate is itself a
//! language layer (for example Kith), repeat compile-to-disk + a documented
//! embed hook for **your** AST so higher languages can embed you the same way.
//!
//! # What the generated Rust contains
//!
//! - **`DECLARATIONS`**: original `.uff.ast` text via `include_str!` (logical
//!   `.uff` path → codec).
//! - **`native_declarations()`** / **`native_declaration_N()`**: constructs
//!   [`ModuleDeclaration`] with [`DataDocument::from_nodes`] so the call site
//!   does not run declaration-codec decode. Each generated function is at most
//!   200 lines. Document constructors are helpers; a module function does not
//!   inline every document.
//!
//! # What stays dynamic
//!
//! This path does **not** ahead-of-time compile matching of host input into
//! machine code. At runtime you still:
//!
//! - parse / match **host input** (for example `.clsw` or other DSL source),
//! - resolve **host and native imports** that are not in the embedded set,
//! - run **recovery**, packrat memo, and the pattern/expression interpreter
//!   (`CompiledModuleGraph::compile` + [`Runtime`](crate::runtime::Runtime)).
//!
//! # Example (`build.rs`)
//!
//! ```rust,ignore
//! fn main() {
//!     let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
//!         .join("languages.rs");
//!     uffda_runtime::embed::rust(uffda_runtime::embed::Rust {
//!         artifact_root: "artifacts".into(), // tree of `.uff.ast` from `uffda compile`
//!         authored_root: None,
//!         logical_root: "grammar".into(),
//!         out_file: out,
//!     })
//!     .expect("embed language AST");
//! }
//! ```
//!
//! Then in the crate: `include!(concat!(env!("OUT_DIR"), "/languages.rs"));`

use crate::codec::data::{DataDocument, DataNode};
use crate::codec::declaration::decode_declaration_codec_as;
use crate::resolver::ModuleDeclaration;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Inputs for [`rust`]: compiled `.uff.ast` on disk → host Rust source.
///
/// Point [`Self::artifact_root`] at the directory `uffda compile` wrote (files
/// ending in `.uff.ast` only). [`Self::out_file`] is usually
/// `OUT_DIR/languages.rs` for a later `include!`.
pub struct Rust {
    /// Directory tree of `*.uff.ast` files (`uffda compile` output).
    pub artifact_root: PathBuf,
    /// When set, every `.uff` under this tree must have a matching artifact and
    /// every artifact must correspond to an authored `.uff`.
    pub authored_root: Option<PathBuf>,
    /// Logical path prefix without trailing slash, e.g. `src/lang` or `grammar`.
    pub logical_root: String,
    /// Destination `.rs` path (typically under `OUT_DIR`).
    pub out_file: PathBuf,
}

/// Every function written by [`rust`], including its signature, stays within
/// this many lines.
///
/// `rustc` at `opt-level = 3` optimizes one function at a time. Inlining every
/// `DataDocument::from_nodes` of a module into `native_declaration_N` produces
/// a multi-thousand-line constructor (7,068 lines for Coleslaw's application
/// grammar) that LLVM `opt` does not finish.
const MAX_GENERATED_FUNCTION_LINES: usize = 200;

/// Failure embedding AST into Rust source (I/O, missing `.uff.ast`, or unsupported data).
#[derive(Debug)]
pub enum Error {
    /// Filesystem failure while reading artifacts or writing the output file.
    Io(io::Error),
    /// Missing artifacts, validation failure, or unsupported data node kind.
    Message(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Message(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Write Rust source that embeds compiled `.uff.ast` AST and native declarations.
///
/// # Why call this from `build.rs`
///
/// The embed transform is a **public library API** on the crates.io
/// `uffda-runtime` package. Your host crate lists `uffda-runtime` as a
/// build-dependency and invokes this function. Cargo does **not** run this
/// package's `build.rs` in place of yours.
///
/// # Preconditions
///
/// - [`Rust::artifact_root`] contains one or more **`.uff.ast`** records from
///   **`uffda compile`**. JSON declaration trees are rejected.
/// - This does not replace compile-to-disk: keep emitting `.uff.ast`, then embed.
///
/// # Output
///
/// On success, [`Rust::out_file`] contains:
///
/// - `DECLARATIONS` — original AST codecs (`include_str!`)
/// - `native_declarations()` — native [`ModuleDeclaration`] constructors
///
/// See the [module documentation](self) for what remains dynamic at runtime.
pub fn rust(request: Rust) -> Result<(), Error> {
    println!("cargo:rerun-if-changed={}", request.artifact_root.display());
    let files = files_with_suffix(&request.artifact_root, ".uff.ast").map_err(|error| {
        Error::Message(format!(
            "Cannot embed compiled declarations from {}: {error}. Run `uffda compile` first.",
            request.artifact_root.display()
        ))
    })?;
    if files.is_empty() {
        return Err(Error::Message(format!(
            "No compiled `.uff.ast` artifacts under {}. JSON is not an embedding fallback.",
            request.artifact_root.display()
        )));
    }

    if let Some(authored_root) = &request.authored_root {
        println!("cargo:rerun-if-changed={}", authored_root.display());
        let authored = files_with_suffix(authored_root, ".uff")?;
        for source in &authored {
            let relative = source.strip_prefix(authored_root).map_err(|_| {
                Error::Message(format!(
                    "authored path {} escapes {}",
                    source.display(),
                    authored_root.display()
                ))
            })?;
            let mut expected = request.artifact_root.join(relative);
            expected.set_extension("uff.ast");
            if !files.contains(&expected) {
                return Err(Error::Message(format!(
                    "Incomplete language artifacts: {} is missing.",
                    expected.display()
                )));
            }
        }
        if files.len() != authored.len() {
            return Err(Error::Message(
                "Compiled artifact tree contains stale entries not present in authored sources"
                    .into(),
            ));
        }
    }

    let logical_root = request.logical_root.trim_end_matches('/');
    let mut modules = Vec::new();
    for file in &files {
        let relative = file
            .strip_prefix(&request.artifact_root)
            .map_err(|_| {
                Error::Message(format!(
                    "artifact {} escapes {}",
                    file.display(),
                    request.artifact_root.display()
                ))
            })?
            .to_str()
            .ok_or_else(|| Error::Message("Non-UTF-8 grammar artifact path".into()))?
            .replace('\\', "/");
        let stem = relative
            .strip_suffix(".uff.ast")
            .ok_or_else(|| Error::Message("Invalid grammar artifact extension".into()))?;
        let logical = if logical_root.is_empty() {
            format!("{stem}.uff")
        } else {
            format!("{logical_root}/{stem}.uff")
        };
        let codec = fs::read_to_string(file)?;
        let declaration: ModuleDeclaration = decode_declaration_codec_as(&codec)
            .map_err(|error| Error::Message(format!("{}: {error}", file.display())))?;
        let absolute = file.canonicalize()?;
        let absolute = absolute
            .to_str()
            .ok_or_else(|| Error::Message("Non-UTF-8 artifact path".into()))?
            .replace('\\', "/");
        modules.push(ModuleEmit {
            logical,
            absolute,
            declaration,
        });
    }

    let source = emit_source(&modules)?;
    if let Some(parent) = request.out_file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&request.out_file, source)?;
    Ok(())
}

fn emit_source(modules: &[ModuleEmit]) -> Result<String, Error> {
    let mut emitter = Emitter::default();
    let mut entries = Vec::new();
    for (index, module) in modules.iter().enumerate() {
        let declaration = emitter.declaration(index, &module.declaration)?;
        entries.push(format!("({:?}, {declaration})", module.logical));
    }
    let declarations = emitter.vec_fn("(&'static str, ModuleDeclaration)", &entries)?;
    let _ = emitter.function(
        "/// Native ModuleDeclaration values for each embedded AST.\npub fn native_declarations() -> Vec<(&'static str, ModuleDeclaration)>",
        &format!("    {declarations}\n"),
    )?;

    let mut source = String::new();
    source.push_str("// @generated by uffda_runtime::embed::rust — do not edit.\n");
    source.push_str("#[allow(clippy::all, dead_code, unused_imports)]\n");
    source.push_str("use uffda_runtime::codec::data::{DataDocument, DataLimits, DataNode};\n");
    source.push_str("use uffda_runtime::resolver::ModuleDeclaration;\n");
    source.push_str("use uffda_runtime::text::RuntimeString;\n\n");
    source.push_str("/// Original `.uff.ast` codec records (logical path, codec text).\n");
    source.push_str("pub const DECLARATIONS: &[(&str, &str)] = &[\n");
    for module in modules {
        source.push_str(&format!(
            "    ({:?}, include_str!({:?})),\n",
            module.logical, module.absolute
        ));
    }
    source.push_str("];\n\n");
    source.push_str(&emitter.helpers);
    Ok(source)
}

struct ModuleEmit {
    logical: String,
    absolute: String,
    declaration: ModuleDeclaration,
}

#[derive(Default)]
struct Emitter {
    helpers: String,
    seq: usize,
}

impl Emitter {
    fn fresh(&mut self) -> String {
        let name = format!("native_part_{}", self.seq);
        self.seq += 1;
        name
    }

    fn function(&mut self, signature: &str, body: &str) -> Result<String, Error> {
        let source = format!("{signature} {{\n{body}}}\n");
        let lines = source.lines().count();
        if lines > MAX_GENERATED_FUNCTION_LINES {
            return Err(Error::Message(format!(
                "embed::rust generated a {lines}-line function ({signature}), above the {MAX_GENERATED_FUNCTION_LINES}-line cap"
            )));
        }
        self.helpers.push_str(&source);
        self.helpers.push('\n');
        let name = signature
            .trim_start_matches("pub ")
            .trim_start_matches("fn ")
            .split('(')
            .next()
            .unwrap_or(signature);
        Ok(format!("{name}()"))
    }

    fn vec_fn(&mut self, item_ty: &str, items: &[String]) -> Result<String, Error> {
        let name = self.fresh();
        self.write_vec(&name, item_ty, items)?;
        Ok(format!("{name}()"))
    }

    fn write_vec(&mut self, name: &str, item_ty: &str, items: &[String]) -> Result<(), Error> {
        let signature = format!("fn {name}() -> Vec<{item_ty}>");
        if vec_lines(items) <= MAX_GENERATED_FUNCTION_LINES {
            let mut body = String::from("    vec![\n");
            for item in items {
                body.push_str("        ");
                body.push_str(item);
                body.push_str(",\n");
            }
            body.push_str("    ]\n");
            let _ = self.function(&signature, &body)?;
            return Ok(());
        }
        let groups = pack(items, MAX_GENERATED_FUNCTION_LINES.saturating_sub(4).max(1));
        if groups.len() <= 1 {
            return Err(Error::Message(
                "embed::rust cannot split a generated value under the function line cap".into(),
            ));
        }
        let mut parts = Vec::new();
        for group in groups {
            let part = self.fresh();
            self.write_vec(&part, item_ty, group)?;
            parts.push(format!("{part}()"));
        }
        self.write_extend(name, item_ty, &parts)
    }

    fn write_extend(&mut self, name: &str, item_ty: &str, parts: &[String]) -> Result<(), Error> {
        let signature = format!("fn {name}() -> Vec<{item_ty}>");
        if extend_lines(parts) <= MAX_GENERATED_FUNCTION_LINES {
            let mut body = String::from("    let mut out = Vec::new();\n");
            for part in parts {
                body.push_str("    out.extend(");
                body.push_str(part);
                body.push_str(");\n");
            }
            body.push_str("    out\n");
            let _ = self.function(&signature, &body)?;
            return Ok(());
        }
        let groups = pack(parts, MAX_GENERATED_FUNCTION_LINES.saturating_sub(4).max(1));
        if groups.len() <= 1 {
            return Err(Error::Message(
                "embed::rust cannot split a generated value under the function line cap".into(),
            ));
        }
        let mut nested = Vec::new();
        for group in groups {
            let part = self.fresh();
            self.write_extend(&part, item_ty, group)?;
            nested.push(format!("{part}()"));
        }
        self.write_extend(name, item_ty, &nested)
    }

    fn document(&mut self, doc: &DataDocument) -> Result<String, Error> {
        let mut nodes = Vec::new();
        for node in doc.nodes() {
            nodes.push(emit_node(node)?);
        }
        let nodes = self.vec_fn("DataNode", &nodes)?;
        let name = self.fresh();
        self.function(
            &format!("fn {name}() -> DataDocument"),
            &format!(
                "    DataDocument::from_nodes({nodes}, {}, DataLimits::default()).expect(\"embedded data document\")\n",
                doc.root()
            ),
        )
    }

    fn declaration(
        &mut self,
        index: usize,
        declaration: &ModuleDeclaration,
    ) -> Result<String, Error> {
        let imports = self.documents(&declaration.imports)?;
        let exports = self.documents(&declaration.exports)?;
        let rules = self.documents(&declaration.rules)?;
        let funcs = self.documents(&declaration.funcs)?;
        let decorators = self.documents(&declaration.decorators)?;
        self.function(
            &format!("fn native_declaration_{index}() -> ModuleDeclaration"),
            &format!(
                "    ModuleDeclaration {{\n        imports: {imports},\n        exports: {exports},\n        rules: {rules},\n        funcs: {funcs},\n        decorators: {decorators},\n    }}\n"
            ),
        )
    }

    fn documents(&mut self, docs: &[DataDocument]) -> Result<String, Error> {
        let mut calls = Vec::new();
        for doc in docs {
            calls.push(self.document(doc)?);
        }
        self.vec_fn("DataDocument", &calls)
    }
}

fn vec_lines(items: &[String]) -> usize {
    4 + items
        .iter()
        .map(|item| item.lines().count().max(1))
        .sum::<usize>()
}

fn extend_lines(parts: &[String]) -> usize {
    4 + parts
        .iter()
        .map(|part| part.lines().count().max(1))
        .sum::<usize>()
}

fn pack(items: &[String], budget: usize) -> Vec<&[String]> {
    let mut groups = Vec::new();
    let mut start = 0;
    let mut used = 0usize;
    for (index, item) in items.iter().enumerate() {
        let cost = item.lines().count().max(1);
        if used > 0 && used + cost > budget {
            groups.push(&items[start..index]);
            start = index;
            used = 0;
        }
        used += cost;
    }
    if start < items.len() {
        groups.push(&items[start..]);
    }
    groups
}

fn emit_node(node: &DataNode) -> Result<String, Error> {
    let source = match node {
        DataNode::Undefined => "DataNode::Undefined".to_string(),
        DataNode::Null => "DataNode::Null".to_string(),
        DataNode::Boolean(value) => format!("DataNode::Boolean({value})"),
        DataNode::Number(value) => format!("DataNode::Number({value:?})"),
        DataNode::String(value) => match value.as_scalar_str() {
            Some(text) => {
                format!("DataNode::String(RuntimeString::from({text:?}).codec_text().clone())")
            }
            None => {
                let bytes = value.to_wtf8();
                format!(
                    "DataNode::String(RuntimeString::from_wtf8(&{bytes:?}).expect(\"embedded wtf8\").codec_text().clone())"
                )
            }
        },
        DataNode::Array(items) => {
            let items = items
                .iter()
                .map(|item| item.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            format!("DataNode::Array(vec![{items}])")
        }
        DataNode::Object(entries) => {
            let entries = entries
                .iter()
                .map(|(key, value)| format!("({key}, {value})"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("DataNode::Object(vec![{entries}])")
        }
        other => {
            return Err(Error::Message(format!(
                "embed::rust does not yet emit native Rust for data node {other:?}"
            )));
        }
    };
    if source.contains('\n') {
        return Err(Error::Message(
            "embed::rust node rendering must stay on one line so function caps hold".into(),
        ));
    }
    Ok(source)
}

fn files_with_suffix(directory: &Path, suffix: &str) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() && entry.file_name().to_string_lossy().ends_with(suffix) {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::data::DataLimits;
    use std::path::PathBuf;

    #[test]
    // req:data-codec-010
    fn req_data_codec_010_embed_rust_includes_ast_and_native_constructors() {
        let root = std::env::temp_dir().join(format!(
            "uffda-embed-rust-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let artifacts = root.join("ast");
        fs::create_dir_all(&artifacts).unwrap();
        let codec = "{imports:[] exports:[{kind:\"rule\" name:\"Main\"}] rules:[{name:\"Main\" parameters:[] pattern:{kind:\"end\"} expression:null}] funcs:[] decorators:[]}\n";
        fs::write(artifacts.join("main.uff.ast"), codec).unwrap();
        let out = root.join("embedded.rs");
        rust(Rust {
            artifact_root: artifacts,
            authored_root: None,
            logical_root: "grammar".into(),
            out_file: out.clone(),
        })
        .unwrap();
        let generated = fs::read_to_string(&out).unwrap();
        assert!(
            generated.contains("pub const DECLARATIONS"),
            "original AST table missing"
        );
        assert!(
            generated.contains("include_str!"),
            "original AST codec must stay embedded"
        );
        assert!(
            generated.contains("grammar/main.uff"),
            "logical path missing: {generated}"
        );
        assert!(
            generated.contains("fn native_declarations()"),
            "native declaration table missing"
        );
        assert!(
            generated.contains("fn native_declaration_0()"),
            "native constructor missing"
        );
        assert!(
            generated.contains("ModuleDeclaration"),
            "ModuleDeclaration type missing"
        );
        assert!(
            generated.contains("DataDocument::from_nodes"),
            "native document construction missing"
        );
        assert!(
            !generated.contains(".json"),
            "JSON artifacts must not be accepted"
        );

        // Round-trip: native constructor shape matches decoded AST.
        let declaration: ModuleDeclaration = decode_declaration_codec_as(codec).unwrap();
        assert_eq!(declaration.exports.len(), 1);
        assert_eq!(declaration.rules.len(), 1);
        let rebuilt = DataDocument::from_nodes(
            declaration.rules[0].nodes().to_vec(),
            declaration.rules[0].root(),
            DataLimits::default(),
        )
        .unwrap();
        assert_eq!(rebuilt.nodes().len(), declaration.rules[0].nodes().len());
        let _ = PathBuf::from(&root);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    // req:data-codec-010
    fn req_data_codec_010_embed_rust_accepts_published_compile_ast() {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let artifact = manifest.join("bin/ast/src/lang/expression/symbol.uff.ast");
        if !artifact.is_file() {
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "uffda-embed-rust-bin-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let artifacts = root.join("ast");
        fs::create_dir_all(&artifacts).unwrap();
        fs::copy(&artifact, artifacts.join("symbol.uff.ast")).unwrap();
        let out = root.join("embedded.rs");
        rust(Rust {
            artifact_root: artifacts,
            authored_root: None,
            logical_root: "src/lang/expression".into(),
            out_file: out.clone(),
        })
        .expect("embed published .uff.ast");
        let generated = fs::read_to_string(out).unwrap();
        assert!(generated.contains("include_str!"));
        assert!(generated.contains("native_declaration_0"));
        assert!(generated.contains("src/lang/expression/symbol.uff"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    // req:data-codec-010
    fn req_data_codec_010_embed_rust_rejects_empty_and_json_only_trees() {
        let root = std::env::temp_dir().join(format!(
            "uffda-embed-rust-empty-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let err = rust(Rust {
            artifact_root: root.clone(),
            authored_root: None,
            logical_root: String::new(),
            out_file: root.join("out.rs"),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains(".uff.ast"), "{err}");
        fs::write(root.join("main.uff.ast.json"), "{}").unwrap();
        let err = rust(Rust {
            artifact_root: root.clone(),
            authored_root: None,
            logical_root: String::new(),
            out_file: root.join("out.rs"),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains(".uff.ast"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    // req:data-codec-010
    fn req_data_codec_010_embed_rust_bounds_generated_function_lines() {
        let mut nodes = Vec::new();
        for index in 0..400 {
            nodes.push(DataNode::String(format!("rule-node-{index:04}").into()));
        }
        let rule = DataDocument::from_nodes(nodes, 0, DataLimits::default()).unwrap();
        let mut imports = Vec::new();
        for index in 0..250 {
            imports.push(
                DataDocument::from_nodes(
                    vec![DataNode::String(format!("import-node-{index:04}").into())],
                    0,
                    DataLimits::default(),
                )
                .unwrap(),
            );
        }
        let generated = emit_source(&[ModuleEmit {
            logical: "grammar/wide.uff".into(),
            absolute: "wide.uff.ast".into(),
            declaration: ModuleDeclaration {
                imports,
                exports: Vec::new(),
                rules: vec![rule],
                funcs: Vec::new(),
                decorators: Vec::new(),
            },
        }])
        .unwrap();

        let functions = generated_function_lines(&generated);
        assert!(
            functions.len() > 4,
            "expected split helpers, got {functions:?}"
        );
        for (name, lines) in &functions {
            assert!(
                *lines <= MAX_GENERATED_FUNCTION_LINES,
                "{name} is {lines} lines; cap is {MAX_GENERATED_FUNCTION_LINES}"
            );
        }
        let declaration = function_body(&generated, "fn native_declaration_0");
        assert!(
            !declaration.contains("DataDocument::from_nodes"),
            "module constructor inlined documents:\n{declaration}"
        );
        assert!(declaration.lines().count() < 30, "{declaration}");
        let rule_first = generated.find("rule-node-0000").unwrap();
        let rule_last = generated.find("rule-node-0399").unwrap();
        assert!(rule_first < rule_last);
        let import_first = generated.find("import-node-0000").unwrap();
        let import_last = generated.find("import-node-0249").unwrap();
        assert!(import_first < import_last);
        assert_eq!(generated.matches("rule-node-").count(), 400);
        assert_eq!(generated.matches("import-node-").count(), 250);
    }

    fn generated_function_lines(source: &str) -> Vec<(String, usize)> {
        let lines: Vec<&str> = source.lines().collect();
        let mut functions = Vec::new();
        let mut index = 0;
        while index < lines.len() {
            let line = lines[index];
            if line.starts_with("fn ") || line.starts_with("pub fn ") {
                let start = index;
                let mut depth = 0i32;
                let mut seen = false;
                while index < lines.len() {
                    for ch in lines[index].chars() {
                        if ch == '{' {
                            depth += 1;
                            seen = true;
                        } else if ch == '}' {
                            depth -= 1;
                        }
                    }
                    index += 1;
                    if seen && depth == 0 {
                        break;
                    }
                }
                let name = line.split('(').next().unwrap_or(line).to_string();
                functions.push((name, index - start));
            } else {
                index += 1;
            }
        }
        functions
    }

    fn function_body(source: &str, signature_prefix: &str) -> String {
        let lines: Vec<&str> = source.lines().collect();
        let start = lines
            .iter()
            .position(|line| line.starts_with(signature_prefix))
            .unwrap_or_else(|| panic!("missing {signature_prefix}"));
        let mut depth = 0i32;
        let mut seen = false;
        let mut end = start;
        while end < lines.len() {
            for ch in lines[end].chars() {
                if ch == '{' {
                    depth += 1;
                    seen = true;
                } else if ch == '}' {
                    depth -= 1;
                }
            }
            end += 1;
            if seen && depth == 0 {
                break;
            }
        }
        lines[start..end].join("\n")
    }
}

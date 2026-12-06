# uffda-build

Build-script helpers for embedding **unmodified** Uffda ModuleDeclaration
**codec** artifacts into a Rust binary or library.

Developed with substantial assistance from [Cursor](https://cursor.com); see the
[repository acknowledgments](https://github.com/justinmchase/uffda#acknowledgments).

This crate never parses `.uff`, never re-lowers declarations, and never rewrites
artifact bytes. Compile grammars with a published `uffda compile`, then point a
`build.rs` at the resulting artifact tree. Data-codec ModuleDeclarations use the
**`.uff.ast`** extension, which is the only compiled artifact format.
`uffda-build` embeds codec records (`*.uff.ast`); a JSON-only bootstrap fails
with guidance to install a published compiler that emits codec records.

## Codec-only embed (`uffda_build::embed`)

Use this when you only need the original `.uff.ast` bytes in the binary and will
decode them later (for example
`Resolver::insert_declaration_codec_source`).

```rust,ignore
// build.rs
fn main() {
    uffda_build::embed(uffda_build::Embed {
        artifact_root: "artifacts".into(),
        authored_root: None,
        logical_root: "grammar".into(),
        out_file: std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
            .join("languages.rs"),
    })
    .unwrap();
}
```

Then `include!(concat!(env!("OUT_DIR"), "/languages.rs"));` for
`DECLARATIONS: &[(&str, &str)]`.

## Prefer `uffda_runtime::embed::rust` for DSL hosts

Host flow is **compile → embed → run** (grammar AST on disk, embed into your
crate, your CLI runs against DSL source). If you want the embed to keep the
**original AST** _and_ emit **native** `ModuleDeclaration` constructors in the
same generated file, call the **published** runtime API instead — not this
crate's codec-only helper:

1. **Compile:** `uffda compile` → `.uff.ast` on disk (unchanged).
2. **Embed:** host `build.rs` depends on **`uffda-runtime` (crates.io)** and
   calls `uffda_runtime::embed::rust`.
3. **Run:** `include!` the output; register modules; `CompiledModuleGraph` +
   `Runtime` in **your** CLI.

```rust,ignore
// build.rs — uffda-runtime as a build-dependency
fn main() {
    uffda_runtime::embed::rust(uffda_runtime::embed::Rust {
        artifact_root: "artifacts".into(),
        authored_root: None,
        logical_root: "grammar".into(),
        out_file: std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
            .join("languages.rs"),
    })
    .unwrap();
}
```

See docs.rs [`uffda_runtime::embed`](https://docs.rs/uffda-runtime/latest/uffda_runtime/embed/)
and [rust-development.md](../../docs/rust-development.md#embedding-a-language-ast-in-a-rust-dsl).
Host input parse, host imports, and recovery remain dynamic at runtime.

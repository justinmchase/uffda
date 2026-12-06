//! Uffda pattern/expression runtime, resolver, formatter, and data codec.
//!
//! # Building a Rust DSL on Uffda
//!
//! The intended host flow is **compile → embed → run**:
//!
//! 1. **Compile** — Author `.uff` grammars. The published `uffda` CLI
//!    (`uffda compile`) parses/lowers them and writes **`.uff.ast`** ModuleDeclaration
//!    codec records on disk. Keep that compile-to-disk step.
//! 2. **Embed** — From your host crate's `build.rs`, call [`embed::rust`]
//!    (depend on **`uffda-runtime` from crates.io as a build-dependency**).
//!    Cargo does **not** run this package's `build.rs` as your hook; you call
//!    the library. The generated Rust keeps the **original AST** and adds
//!    **native** [`resolver::ModuleDeclaration`] constructors.
//! 3. **Run** — Your **own** product CLI (not the `uffda` binary) loads the
//!    embedded declarations, compiles a [`module::CompiledModuleGraph`], and
//!    drives [`runtime::Runtime`] to parse/match/execute **host** input
//!    (your DSL's source files).
//!
//! ## Which crates to depend on
//!
//! | Crate | Why |
//! |-------|-----|
//! | **`uffda-runtime`** | Resolver, `CompiledModuleGraph`, `Runtime`, codec adapters, and [`embed::rust`]. Normal + build dependency for DSL hosts. |
//! | `uffda-build` | Optional. Codec-only `include_str!` embed of `.uff.ast` bytes (no native constructors). |
//! | `uffda-codec` / `uffda-heap` | Pulled in by `uffda-runtime`; depend directly only for standalone codec or heap use. |
//!
//! Do **not** enable this repo's `embed-languages` feature in a downstream DSL:
//! that feature embeds *Uffda's* product grammars for the `uffda` CLI.
//!
//! ## Host CLI pattern
//!
//! - Ship a dedicated binary (`my-dsl`, `cslw`, …) with commands that fit your
//!   language (often parse / check / run).
//! - At startup (or first use): register embedded modules on a
//!   [`resolver::Resolver`] (`insert_declaration` from
//!   `native_declarations()`, or `insert_declaration_codec_source` from
//!   `DECLARATIONS`), `load_graph` the language entry URL, then
//!   [`module::CompiledModuleGraph::compile`].
//! - Parse host source with [`runtime::Runtime::with_mode`] (or related
//!   constructors), `run`, then read the match / serialized AST.
//! - Host/native imports outside the embed, recovery, and packrat matching
//!   stay **dynamic** at process runtime.
//!
//! See [`embed`] for the embed API contract and a `build.rs` example. The crate
//! readme (`docs/rust-development.md`) expands the same flow for humans and
//! agents reading crates.io.

#![forbid(unsafe_code)]

pub mod builtins;
pub mod cli;
#[path = "codec_runtime/mod.rs"]
pub mod codec;
pub mod coercion;
pub mod compile;
pub mod diagnostics;
pub mod embed;
pub mod environment;
pub mod evaluate;
pub mod expression;
pub mod format;
pub mod globals;
pub mod highlight;
pub mod languages;
pub mod lsp;
pub mod mcp;
pub mod module;
pub mod output;
pub mod pattern;
mod program;
pub mod project;
pub mod provenance;
pub mod resolver;
pub mod runtime;
mod selective_memo;
pub mod source_paths;
pub mod text;
pub mod value;

#[cfg(test)]
mod gc_tests;
pub mod json;
#[cfg(test)]
mod lang_tests;
#[cfg(test)]
mod test_sync;
#[cfg(test)]
mod traceability_tests;

#[cfg(test)]
mod string_acceptance {
    #[test]
    // req:runtime-strings-002
    fn public_lossless_decoder_and_value_execution_survive_collection() {
        let ast = crate::json::from_str(r#"{"kind":"value","value":"\ud800"}"#).unwrap();
        let mut evaluation = crate::evaluate::Evaluation::new(ast);
        let value = evaluation.finish().unwrap();
        evaluation.collect();
        assert_eq!(
            evaluation
                .read(&value, |value| crate::coercion::string_text(value)
                    .unwrap()
                    .as_utf16()
                    .to_vec())
                .unwrap(),
            vec![0xd800]
        );
    }
}

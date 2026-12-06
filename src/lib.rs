//! Uffda pattern/expression runtime, resolver, formatter, and data codec.
//!
//! # Building a Rust DSL on Uffda
//!
//! Three run modes are all supported: **from source**, **from precompiled AST**,
//! and **fully embedded**. Precompile and embed are optimizations; every API
//! stays fully dynamic at runtime, and a host CLI must always be able to run
//! directly from raw source (the way Node runs JavaScript).
//!
//! A common production shape is **compile → embed → run**:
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
//! ### Your grammar vs Uffda's `embed-languages` feature
//!
//! - **Embed your own `.uff`:** compile *your* sources to `.uff.ast`, then call
//!   [`embed::rust`] on *that* artifact tree from *your* `build.rs`. That is
//!   how a layer such as Kith (or Coleslaw) gets its grammar into its crate.
//! - **Do not enable `uffda-runtime`'s `embed-languages` feature** in a
//!   downstream crate. That Cargo feature exists only so the **`uffda` product
//!   CLI** can ship Uffda's built-in grammars from this repository's `./bin`.
//!   It does not embed *your* language; turning it on pulls Uffda's product
//!   ASTs, not yours.
//!
//! ### Languages are layers
//!
//! A mid-level language (Kith is the example) is itself a layer: it embeds its
//! Uffda grammar as above, then applies the **same compile-to-disk + build-hook
//! embed** pattern to **its own** AST (for example `.kith` artifacts). Document
//! and expose that hook (library API + docs) so a higher-level language can
//! embed and consume the layer the same way this crate exposes [`embed::rust`].
//!
//! ## Host CLI pattern
//!
//! - Ship a dedicated binary (`kith`, `cslw`, …) with commands that fit your
//!   language (often parse / check / run).
//! - Prefer embedding for shipped builds when useful: register modules on a
//!   [`resolver::Resolver`] (`insert_declaration` from
//!   `native_declarations()`, or `insert_declaration_codec_source` from
//!   `DECLARATIONS`), `load_graph` the language entry URL, then
//!   [`module::CompiledModuleGraph::compile`].
//! - Parse host source with [`runtime::Runtime::with_mode`] (or related
//!   constructors), `run`, then read the match / serialized AST.
//! - **Always keep the dynamic path.** Static compile optimizations are
//!   welcome, but every API remains available at runtime. Support all three
//!   modes — run from raw source, from precompiled AST, and fully embedded —
//!   without treating precompile/embed as a replacement for running from
//!   source.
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

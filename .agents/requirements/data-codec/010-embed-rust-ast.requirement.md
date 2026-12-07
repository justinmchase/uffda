---
id: data-codec-010
title: Published runtime embed::rust writes AST codec and native ModuleDeclaration Rust
spec_ref: ".agents/specifications/data-codec.spec.md#static-rust-embedding; .agents/specifications/data-codec.spec.md#compiled-moduledeclaration-artifacts"
---

# Embed Rust from compiled AST

## Requirement

Preconditions:

- A published `uffda compile` has emitted one or more `.uff.ast` ModuleDeclaration
  codec records under an artifact root.

Expected behavior:

- `uffda_runtime::embed::rust` MUST be a public library API on the published
  `uffda-runtime` crate (callable from a consumer `build.rs` as a build
  dependency). It MUST NOT require a separate unpublished transform binary.
- The API MUST take compiled `.uff.ast` AST artifacts (an artifact directory of
  codec records) and write a Rust source file.
- The generated Rust MUST embed each original AST codec (via `include_str!` or
  equivalent) under its logical `.uff` identity.
- The generated Rust MUST also define native constructors that return
  `ModuleDeclaration` values for those artifacts without calling codec decode at
  the construction call site.
- Each generated function MUST be at most 200 lines, including its signature.
  `native_declaration_N` MUST NOT inline every document of that module. Node
  lists that do not fit MUST be split across functions that concatenate into
  the same `DataDocument::from_nodes` call, preserving order and root index.
- Missing codec artifacts or non-`.uff.ast` trees MUST fail explicitly. JSON
  declaration artifacts MUST NOT be accepted.
- `uffda compile` MUST still emit `.uff.ast` on disk; this embed path consumes
  those files and MUST NOT replace compile-to-disk.

Postconditions:

- A host crate can `include!` the generated file and register either the
  embedded AST codecs or the native `ModuleDeclaration` values.
- Tests: `src/embed.rs` (`req_data_codec_010_*`), including
  `req_data_codec_010_embed_rust_bounds_generated_function_lines`.

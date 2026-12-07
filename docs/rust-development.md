# Rust development

This crate provides the production Rust runtime and CLI. The six batch commands (`compile`,
`parse`, `exec`, `match`, `run`, `fmt`) are implemented, plus stdio `mcp` /
`lsp` servers (MCP: version, parse/match/compile, highlight, session
open/load/list_modules/eval/describe/query/patch/walk/close, and loopback
display open/render; LSP: initialize, document sync, `.uff` parse diagnostics).
Release `uffda-*` assets and the Linux installer are this Rust CLI.

Developed with substantial assistance from [Cursor](https://cursor.com); see the
[repository acknowledgments](https://github.com/justinmchase/uffda#acknowledgments).

## Running the CLI

From the repository root with a normal Rust toolchain on `PATH`:

```sh
cargo run --features embed-languages --bin uffda -- --help
printf '%s' '{"kind":"number","value":42}' | \
  cargo run --features embed-languages --bin uffda -- exec --ast
printf '%s' '{"kind":"any"}' | \
  cargo run --features embed-languages --bin uffda -- match --ast --input 'hello'
```

Build a standalone executable with:

```sh
cargo build --features embed-languages --release --bin uffda
printf '%s' '{"kind":"value","value":"hello"}' | \
  ./target/release/uffda exec --ast
```

Standalone codec streaming and all-six-command acceptance are documented in
[the codec measurement report](../tests/perf/README.md#rust-data-codec-acceptance).
`examples/codec_probe.rs` is a public-library acceptance consumer, not a new
product CLI command. It reads arbitrary byte chunks, emits records before EOF,
round-trips native values through a collected arena, and surfaces malformed
input or output failures. Benchmark-only gzip support is a dev dependency; it
does not change runtime, CLI, or compiled-artifact formats.

Checks and release builds target native Linux, Windows, and macOS on x86_64 and
aarch64, using one unchanged published-compiler language artifact tree. Release
assets are named `uffda-*`. The Linux `install.sh` installs that `uffda` binary.

AST input comes from a file or standard input, not `-e` (matching the existing
CLI's AST-input restriction). Default exec/match/run output is the approved data
codec: arrays are whitespace-separated, object keys are quoted, top-level
strings are quoted, and undefined/native values retain their codec
representation. `--json` explicitly selects JSON compatibility output.
Usage/execution failures use exit code 2; invalid project configuration uses
exit code 3. JSON output runs the runtime's serializer, including native and
authored `toJSON` hooks through the same scheduler. Pending work belongs to
execution state, not a Promise language value; Rust deliberately does not
reproduce JavaScript's empty-object serialization of pending hooks.

Runtime values, symbol descriptions, property keys, authored string segments and
typed AST literals use `RuntimeString`, preserving every UTF-16 code unit.
`json::from_str` is the lossless JSON/AST entry point; `json::JsonValue`
preserves nested string values and keys before typed deserialization. Importing
an existing `serde_json::Value` only imports the scalar data it already
contains—it cannot recover lone surrogates rejected by an earlier decoder.

Length, indexing and slicing use UTF-16 offsets; iteration and pattern input
normalization use paired code-point items. JSON output escapes isolated
surrogates, including object keys and `toJSON` arguments. Scalar UTF-8 output,
Uffda source display, formatter output and hashing explicitly reject isolated
units. Root provenance retains the specified code-point positions; slicing a
surrogate pair retains its character span, and a pair formed across concatenated
segments covers both contributing spans. The shared string corpus lives in
`tests/rust/string-fixtures.json`.

`ExpressionExecution::step_status` distinguishes completed work, cooperative
yielding and suspension. Explicit host callable values suspend ordinary calls
with rooted arguments. `Evaluation::drive` polls host futures outside collector
mutation scopes; completion returns a retained value or safely materializes a
new value in the originating arena. No executor dependency or Promise language
value is required. Pattern-owned expressions, iterable drains, parameter
patterns and rule execution forward requests to the same owning continuations.
`Runtime::drive` uses the shared host driver. `Runtime::pattern_from_source` and
`Runtime::from_source` accept an explicitly identified asynchronous producer.
`drive_external` distinguishes input delivery from host calls and polls both
outside collector scopes. Each input completion supplies one arbitrary runtime
value or explicit EOF; delivery is demand-driven, with no read-ahead. Cached
prefixes preserve backtracking and memo identity. Errors and cancellation are
explicit. Prefix snapshots structurally share immutable storage: append and
indexed lookup take logarithmic work without copying prior items. Fixed input
still uses its original vector storage. `PatternInput::stream` and
`PatternRequest::stream` now use `InputBuffer`; host-supplied fixed vectors
convert with `.into()`. Memo eviction is proof-driven: completed entries before
the live low-water mark are compacted without discarding active growth or its
dependencies. Incomparable nested/computed domains are retained conservatively.
All transient memos are released when parsing completes, while delivered match
graphs remain rooted. Live sources retain delivered items, and retained
historical snapshots keep their shared branches alive; there is no universal
constant-memory guarantee for retained input or unresolved backtracking.

`Runtime::reparse_edit` accepts a completed fixed-input parse, the complete
post-edit input, and outer-stream `at`/`removed`/`inserted` item counts. Reuse
requires unchanged descendant observations, including lookahead and rejected
attempts, not just an unchanged consumed span. Identical JSON prefix arrays and
objects permit reuse of enclosing rules with nested inputs. Reused graphs are
remapped to the fresh input domain without mutating prior matches. Recovery and
unproven downstream/computed domains are conservatively re-evaluated. Invalid
edit ranges, lengths, and overflowing counts leave the prior parse usable.

Source `parse`, `exec`, `match`, `run`, and file/glob `compile` execute the
existing embedded languages and compiler. Source/AST executable acceptance and
expanded formatter/recovery tests pass. Source grammars receive a scalar source
string, while text subjects remain iterable streams.

`fmt` now supports stdin, files/globs/default discovery, JSON results, and
`--check` without writes. It reads language and formatter metadata through the
rule runtime, including project declarations loaded through normal artifact
resolution. Built-in formatter, stdin/check, exclusion/idempotence, and
project-language ownership and custom nonexported formatter tests pass.
Recovered parses emit their AST plus complete ordered diagnostics/nonzero;
compile/format do not write recovered input. Module and standalone pattern
recoveries emit values plus diagnostics/nonzero.

```sh
cargo run --features embed-languages -- exec -e '(add 20 22)'
./target/release/uffda exec -e '[1 2]'
# [1 2]
./target/release/uffda exec -e '{ a: [1 2] }'
# {["a"]: [1 2]}
printf 'export Main;rule Main=any;' |
  cargo run --features embed-languages -- fmt -
```

Implicit interpolation/formatting accepts scalars only: arrays, objects and
callables have no universal text conversion. Use authored patterns/expressions
to choose a domain representation, or explicitly request `(json v)`. JSON
serialization of callable values is an error; function implementation source is
never a representation.

Default codec output does not invoke conversion hooks. Cycles, aliases,
callables, symbol keys and unsupported values fail explicitly rather than
silently losing information.

CLI compatibility is verified by a persistent reference matrix: 2,142 argument
cases and 210 process executions across all six supported commands. It covers
ordered validation conflicts, repeated flags, mode selection, source/AST
transports, subjects, configurations, contextual help, failures, generated
artifacts, and formatting writes/checks. Both runtimes verify the same
snapshots. Native diagnostic prose is intentionally not byte-matched; structured
error fields and nonempty messages remain checked. Preview help omits deferred
MCP/LSP, and default codec strings intentionally differ from reference text
display.

The checked-in JSON snapshots under `tests/rust/` preserve the former reference
implementation's accepted outcomes. Rust tests consume them independently; the
Deno reference runtime and its snapshot generator are retired. Deliberate
contract changes update specifications, requirements, fixtures, and tests
together rather than regenerating expectations from the current implementation.

## Native data codec API

The Rust library exposes the approved authored data grammar through
`codec::data::DataDecoder`. `push_some` consumes through at most one record
boundary and returns both the consumed byte count and an owned data document;
call `finish` to deliver a final record without a trailing newline. A document
can be materialized inside a `uffda_heap::Mutation` as native runtime values or
encoded compactly/prettily. BigInt, Date and Error are collector-backed runtime
values; codec export rejects unsupported values, aliases, cycles and
symbol-keyed objects instead of silently losing information.

The CLI also accepts `--input-data` and `--input-data-file` for match/run and
uses codec records as its default execution output. `exec --json` still uses
JSON semantics: BigInt serialization fails, Date serializes as its UTC RFC3339
instant, and an Error with no enumerable user fields serializes as `{}`. Use the
data codec for lossless native-value round trips.

## Development

Install a stable Rust toolchain and the platform's native linker. Before pushing
Rust changes, run the same gate as the Checks workflow:

```sh
cargo xtask check             # fmt --check, clippy -D warnings, test
cargo xtask fix               # cargo fmt, then check
```

Single-step aliases (`.cargo/config.toml`):

```sh
cargo fmt-rust / cargo fmt-rust-check
cargo clippy-rust
cargo test-rust
```

### Packaging

| Channel               | Ships                                                                            |
| --------------------- | -------------------------------------------------------------------------------- |
| crates.io (libraries) | `uffda-runtime`, `uffda-codec`, `uffda-heap`, `uffda-heap-derive`, `uffda-build` |
| GitHub Releases       | Product `uffda` CLI (ASTs embedded at build time)                                |
| JSR                   | `.uff`, `.uff.ast` (data-codec ModuleDeclarations); `jsr:` resolution            |

Compiled ModuleDeclarations on disk use only the **`.uff.ast`** extension for
the data-codec record. Resolvers and `uffda-build` use codec records directly.
Value decoding is independent of language loading, breaking the
codec/bootstrap cycle. JSON-only dependencies and explicit JSON declarations
remain supported; they are distinct from compiled `.uff` artifacts.

Use [`uffda-codec`](../src/codec/README.md) directly for strict reading/writing
without the runtime, grammar loader, resolver or collector. Runtime expressions
expose `to_codec(value)` / `from_codec(text)` with no converter or options
argument. These single-value functions omit the stream-record newline on
serialization and require exactly one value on deserialization.

The standalone crate lives under `src/codec/`. Runtime adapters live separately
under `src/codec_runtime/`, exposed as `uffda_runtime::codec`, so Cargo includes
them in the runtime package instead of treating them as nested-crate files.

See [rust-crates.md](./rust-crates.md) for the release publishing process and
crates.io OIDC configuration.

### Building a Rust DSL on Uffda (compile → embed → run)

This is the path an agent or human should follow when pointed only at this repo
and crates.io. The product CLI is **yours**; the published `uffda` CLI is the
**grammar compiler**.

Three run modes are all supported: **from source**, **from precompiled AST**,
and **fully embedded**. Static compile optimizations are welcome, but every
API stays fully dynamic and available at runtime. A host CLI must always be
able to run directly from raw source files, the way Node runs JavaScript.
Precompile and embed are optimization options, not a replacement for the
dynamic path. The steps below describe the common **embedded** production
shape.

#### Intended flow (embedded shape)

1. **Compile (parse/lower grammar to AST on disk)**  
   Author `.uff` sources. Run the published CLI:
   `uffda compile [--config uffda.jsonc] <sources…>`.  
   Output: **`.uff.ast`** ModuleDeclaration codec records (only supported
   compiled declaration format). Do not skip this step; embedding reads those
   files. Loading those artifacts (or raw `.uff`) at runtime without an embed
   remains a supported mode.

2. **Embed (into the host Rust crate)**  
   In the host's `build.rs`, depend on **`uffda-runtime` (crates.io) as a
   build-dependency** and call **`uffda_runtime::embed::rust`**. Cargo does
   **not** run Uffda's `build.rs` as your hook — you call the library.  
   Generated Rust keeps the **original AST** (`DECLARATIONS` + `include_str!`)
   **and** **native** `ModuleDeclaration` constructors (`native_declarations()`).
   Each generated function is at most 200 lines: `native_declaration_N` calls
   per-document helpers, and a long node list is concatenated into one
   `from_nodes` call.
   Optional: you may instead run from disk AST or from source with the same
   resolver/runtime APIs.

3. **Run (host CLI against DSL source)**  
   Ship your own binary. At process start (or first use): register modules on a
   `Resolver` (embedded, disk AST, or freshly compiled from source),
   `load_graph` the language entry, `CompiledModuleGraph::compile`, then
   `Runtime::with_mode` (or related APIs) to parse/match/execute **host**
   input.

```text
.uff  --(uffda compile)-->  .uff.ast  --(embed::rust in build.rs)-->  host binary
                                                                      |
                                                         Runtime parses DSL source
```

#### Crates to depend on (and why)

| Crate                        | Role for a DSL host                                                                                                                                                            |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **`uffda-runtime`**          | Primary library: resolver, `CompiledModuleGraph`, `Runtime`, codec adapters, **`embed::rust`**. Use as a normal dependency **and** a build-dependency when embedding.          |
| `uffda-build`                | Optional. Embeds unmodified `.uff.ast` bytes only (`DECLARATIONS` for `insert_declaration_codec_source`). Prefer `embed::rust` when you want AST **plus** native constructors. |
| `uffda-codec` / `uffda-heap` | Transitive via `uffda-runtime`. Depend directly only for standalone codec I/O or heap experiments.                                                                             |
| `url`, `serde_json`          | Typical peers for module URLs and JSON AST interchange.                                                                                                                        |

#### Your `.uff` vs Uffda's `embed-languages` feature

Two different things:

1. **Embed your own grammar** — Compile _your_ `.uff` with `uffda compile` to
   _your_ `.uff.ast` tree, then call `uffda_runtime::embed::rust` from _your_
   `build.rs` on that tree. That is how an upstream layer such as **Kith** (or
   Coleslaw) puts its Uffda grammar into its crate. You never need Uffda's
   product feature flag for that.
2. **`embed-languages` on `uffda-runtime`** — A Cargo feature of _this_
   repository only. It embeds **Uffda's built-in grammars** from `./bin` so the
   **`uffda` product CLI** can ship them. Downstream DSL crates should leave it
   off: enabling it does not embed your language; it pulls Uffda's product ASTs.

#### Languages are layers (expose the same hook upward)

A mid-level language is a **layer**, not a leaf. After it embeds its Uffda
`.uff` grammar as above, it should follow the **same compile-to-disk +
build-hook embed** pattern for **its own** AST (for example Kith compiling to
`.kith` artifacts and offering a library embed API for those). Document and
publish that hook so a higher-level language can embed and consume the layer the
way hosts consume `uffda_runtime::embed::rust`.

```text
Uffda (.uff → .uff.ast → embed::rust)
   └─ Kith (embeds Uffda grammar; .kith → its own embed hook)
         └─ Coleslaw / other hosts (embed Kith the same way)
```

#### Host CLI patterns

- **Own binary and UX** — e.g. `kith` / `cslw` `parse|check|run`, not wrapping
  `uffda` as the end-user tool. Use `uffda` at **build** time to compile `.uff`.
- **Embed once per host build** — `build.rs` → `OUT_DIR/languages.rs` →
  `include!`. Register with `insert_declaration` (native) or
  `insert_declaration_codec_source` (codec table).
- **Runtime loop** — `Resolver` → `load_graph(entry)` →
  `CompiledModuleGraph::compile` → `Runtime::with_mode(graph, entry, …)` →
  `run` → read match / `serialize_result`. Same shape as
  [`src/consumer`](../src/consumer) (codec embed + run) and the library
  surfaces used by `src/cli.rs`.
- **Always dynamic** — Static compile and embed optimizations are welcome, but
  every public API stays fully dynamic and available at runtime. The host CLI
  must always be able to run directly from **raw source files**, the way Node
  runs JavaScript. Three run modes are all supported: **from source**, **from
  precompiled AST**, and **fully embedded**. Precompile and embed are
  optimization options, not a replacement for the dynamic path. Host input
  parse, host/native imports, recovery, packrat memo, and graph
  compile/interpret remain available without an embed.

#### `build.rs` example

```rust,ignore
fn main() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
        .join("languages.rs");
    uffda_runtime::embed::rust(uffda_runtime::embed::Rust {
        artifact_root: "artifacts".into(), // directory of `.uff.ast`
        authored_root: None,
        logical_root: "grammar".into(),
        out_file: out,
    })
    .expect("embed language AST");
}
```

API detail: docs.rs
[`uffda_runtime::embed`](https://docs.rs/uffda-runtime/latest/uffda_runtime/embed/),
[`src/build/README.md`](../src/build/README.md), crate root rustdoc on
`uffda-runtime`.

Library builds of _this_ repository default to **no** product grammars. Enable
`--features embed-languages` (CI, `cargo xtask`, `cargo build-uffda`) so the
product `uffda` binary embeds `bin/ast/src/lang/`.

If `./bin` is missing for a product build, bootstrap from the repository root
with the previous published `uffda` binary:

```sh
uffda compile 'src/lang/**/*.uff'
```

The Cargo build only reads those artifacts and generates an include table; it
never parses `.uff`, re-lowers declarations, or rewrites artifacts.

Rust unit tests are co-located with their implementations. Collector integration
tests are in `src/gc_tests.rs` and cite requirements using `req:` comments. The
current specs auditor does not recognize Rust inline tests; verify these
citations separately rather than adding placeholder TypeScript tests to satisfy
its discovery rules.

## Memory management

Runtime code uses the collector only through the `uffda-heap` crate
(`src/heap`), which owns the `Gc`, `RefLock`, `Arena`, `Mutation`, dynamic
root, and `Collect` APIs and its own derive macro. Cargo features select the
implementation:

- `uffda-heap/gc-arena` (default): the `gc-arena` collector described below.
- `heap-leak`: a diagnostic backend that never frees. It isolates collector
  behavior when investigating memory faults and must not ship.
- The binary uses the system allocator by default. An optional `mimalloc`
  feature exists for experiments only; stress runs under WSL saw intermittent
  segfaults and wrong-result exits with mimalloc enabled and none with the
  system allocator.
- `PatternMatch` child lists use `MatchChildren` (empty / one / two inline, then
  `Vec`) so leaf and unary/recover wrappers do not allocate a child vector on
  every match.
- `ObjectProperties::set` parses array-index keys from UTF-16 without allocating
  UTF-8/`to_string` copies; ordinary identifier keys take the append fast path.
  `RuntimeString` keeps its scalar UTF-8 cache on `From<&str>`/`From<String>`
  and `to_utf8`/`sha256` reuse it.
- Environment binding names are `Rc<str>`, so variable captures reuse the
  compiled pattern's name instead of allocating a fresh `String` per match.
- `Languages` keeps a process-long GC session: module bindings stay warm across
  parse/compile calls while match trees are cleared after serialization.
  Multi-file `compile` prefetches source text and runs two warm worker heaps in
  parallel, merging units in plan order.

The default backend is `gc-arena` 0.7.0:

- Exact tracing and cycle detection, with derived trace implementations.
- Branded lifetimes prevent pointers escaping or crossing arenas.
- GC-aware mutable cells enforce write barriers.
- Dynamic roots let retained handles live outside mutation callbacks.
- Collection occurs outside mutation callbacks.

Unlike `Rc`, unreachable cycles can be reclaimed. Unlike an embedded JavaScript
engine, this does not introduce a second language runtime.

Its limitations matter: arenas are single-threaded, collection cannot run inside
a mutation callback, and async futures cannot directly retain branded pointers
across callback boundaries. The evaluator uses explicit execution frames and
roots pending values, allowing collection between frames. It services allocation
debt after each frame; a frame may still do work proportional to an aggregate's
size. Async invocation must retain suspended state before awaiting external
work.

Current coverage includes primitive equality, aggregate identity and sharing,
ordered object storage, captured lexical environments, external roots (including
a root held across a suspended future), cyclic reclamation, and repeated
allocation/collection. Closure tests include actual lambda execution, captured
callable reuse, 20,000-level invocation nesting, and reclaimable
object/closure/environment cycles. Rule, module-cache, memo, and real
async-invocation rooting are covered by runtime and host integration tests.

## Expression execution

`Expression` decodes the current artifact discriminators for
number/boolean/value literals, reference/member access, array/object
initialization, interpolation, negation, invocation, and lambdas. `Evaluation`
flattens the syntax into immutable shared programs and runs resumable `step()`
calls; `finish()` returns an arena-isolated rooted result, and `read()` observes
it within the runtime.

Supported initialization includes array/string spreads, named/string-or-number
computed keys, and object/array spreads. Member support currently covers object
properties and array index/length access. Undefined remains distinct from a
missing binding; unresolved references and child errors propagate explicitly.
Errors remain failures on subsequent calls. Both execution and pending-tree
cleanup are tested at 20,000 nesting levels.

Shared fixtures in
[tests/rust/expression-fixtures.json](../tests/rust/expression-fixtures.json)
preserve compatibility with the retired TypeScript implementation. The Rust
runtime additionally forces collection after every frame. Run the Rust tests
that exercise these fixtures with:

```sh
npm run test:rust
```

String interpolation and unary `not` now execute through the same frame stack.
Scalar text and number formatting remain supported. Object/array/callable text
conversion is intentionally rejected under the updated contract; `join` only
converts scalar elements. Explicit data JSON and asynchronous non-callable
JSON-hook behavior have compatibility tests. Lossless UTF-16 strings and explicit
async suspension follow the contracts described above. Deep strings, arrays,
negation and default Uffda output traversal are tested at 20,000 levels.

## Pattern and provenance execution

`PatternExecution` implements the artifact pattern kinds on the supported value
types, including iterator-protocol and rule integration. It
uses GC-rooted continuation frames and match trees, restores failed branches,
and validates repetition bounds and progress. Real lambda invocation uses this
matcher before evaluating its body in the captured lexical environment. `_`
resolves the current match value; repeated calls do not leak parameter bindings
into their callers. Failures unwind invocation context as well as temporary
values.

Values carry immutable span-only provenance wrappers. Equality and coercion
observe raw values; bindings, arguments, members, spreads, and nested streams
carry wrappers. Strings retain Unicode character provenance through compact
runs. Retaining a value does not retain its producing match tree. `read()`
observes a rooted result's raw outer value; `read_with_provenance()` allows
tooling to inspect its wrapper. Neither API reduces undefined or callables to
JSON.

The 36 native globals, declared/imported funcs, symbols, maps/sets, iterator
factories, and canonical declaration subjects have implementations and targeted
tests. Rule execution, metadata, memoization, left recursion, recovery,
provenance, and async integration are covered by requirement-cited runtime tests.
Unsupported forms fail explicitly rather than silently producing a value.

## Module loading

The runtime loads `.uff` and `.json` modules. Arbitrary `.ts`/`.js`
declaration-file loading is unsupported; controlled host injection is not
file loading. The filesystem declaration loader provides URL-keyed identity,
direct JSON validation, structured read/parse errors, and `.uff` artifact
remapping under an explicit absolute layout. It never reads `.uff` source or
re-lowers imported artifacts. The shared module corpus covers outer declaration
shape validation. The resolver now also links module graphs and supports JSR
packages, blocking HTTP data transport, checksum-validated caches, lockfiles,
import maps, reexports, and cycles. Resolver, module-runtime, and host integration
tests cover these paths, including the shared semver and graph corpora.

# Code Obfuscator and AST Inspector

A browser-based JavaScript obfuscator and AST inspector. The entire
transformation engine is written in Rust, compiled to WebAssembly, and runs
client-side with no backend.

## Status

Feature-complete for v1: lexer, parser, AST, code generator, all five
obfuscation passes, the WebAssembly bridge, and the frontend workbench are
implemented and tested. The Rust side is verified by 36 automated tests,
including end-to-end semantic-equivalence tests that execute both the
original and obfuscated code in Node.js and assert identical output across
every preset and every pass combination.

The actual `.wasm` binary has not been built in this environment (see
"Building the WebAssembly bridge" below for why, and the exact commands to
produce it on your own machine).

## Architecture

- `engine/` — Rust crate compiled to WebAssembly via `wasm-pack`.
- `web/` — Vite + TypeScript frontend workbench. Plain TypeScript and
  CodeMirror 6, no UI framework.

## Supported language subset

Variable declarations (`var`, `let`, `const`), function declarations, `if` /
`else`, `while` and `for` loops, `return`, numeric literals (decimal and
`0x` hex), string literals, booleans, `null`, arithmetic, comparison,
bitwise and shift operators, logical `&&` / `||`, prefix and postfix
`++` / `--`, compound assignment (`+=`, `-=`, `*=`, `/=`), and function
calls. Member access (`a.b`), arrays, objects, and arrow functions are out
of scope for v1 — see "Known limitations" below for how the presets work
around this.

## Obfuscation passes

Each pass is a pure `Program -> Program` transformation in
`engine/src/passes/`, composed in a fixed order by `passes::apply`
(mangling, then string encoding, then constant obfuscation, then dead code
injection, then control-flow flattening):

- **Identifier mangling** (`mangle.rs`) — collects every declared name
  (function names, parameters, `var`/`let`/`const` names) across the whole
  program and renames each to a unique `_0xNNNN` identifier. Free/global
  identifiers (like `print`, the sandbox's output function) are never
  touched because they are never collected as declarations.
- **String encoding** (`strings.rs`) — replaces each string literal with a
  call into an injected decoder function, backed by a hex-encoded lookup
  table. The decoder is emitted as a small raw JavaScript header (using
  `String.fromCharCode` and array indexing) rather than represented in the
  AST, since those operations are outside the parsed subset.
- **Constant obfuscation** (`constants.rs`) — replaces integer literals
  with an equivalent arithmetic identity (XOR-mask, offset add/subtract, or
  shift-based), chosen with a seeded deterministic RNG so builds are
  reproducible.
- **Dead code injection** (`deadcode.rs`) — inserts `if` branches with an
  opaque-false numeric predicate (e.g. `(a * a) === b` where `b` is
  constructed to never equal `a * a`) at random positions throughout the
  AST, including inside nested blocks.
- **Control-flow flattening** (`flatten.rs`) — rewrites each function body
  into a `_state` dispatcher driven by a `while` loop and an if/else-if
  chain (an equivalent of a `switch`, since `switch` is not part of the
  parsed subset). Top-level `let`/`const`/`var` declarations are hoisted to
  the top of the function so later cases can still see them; `const` is
  downgraded to `let` since the pattern requires reassignment outside the
  original declaration site.

## Known limitations

- **No member access.** The parsed subset has no `.` operator, so the demo
  presets avoid `.length`, `.charCodeAt`, etc. The sandbox instead exposes a
  single bare global function, `print(value)`, for producing observable
  output — this needs no grammar changes since it is an ordinary function
  call.
- **String-decoder and dead-code boilerplate are raw text, not AST nodes.**
  They are never re-parsed by the engine; they are valid, hand-verified
  JavaScript emitted directly into the output.
- **Control-flow flattening only rewrites a function's own top-level
  statement list**, not recursively into nested blocks, matching the
  original spec's scope ("sequential statements inside a function").
- **Nested function declarations placed inside a flattened branch** change
  from function-scoped hoisting to block-scoped, a subtle edge case real
  obfuscators share; it does not affect the bundled presets.

## Building and testing the engine locally

```
cd engine
cargo build
cargo test
cargo build --release
cargo run --example demo
```

`cargo test` runs 36 tests: 13 focused unit tests collocated with the
passes and metrics modules, lexer/parser tests, codegen round-trip tests
(including precedence edge cases), and semantic-equivalence tests that
shell out to `node` to execute both the original and obfuscated versions of
every preset under every pass combination and diff their output.

## Building the WebAssembly bridge

This was written and verified to compile on the native host target (
wasm-bindgen's macros do not require the wasm32 target to type-check), but
actually producing the `.wasm` binary needs the `wasm32-unknown-unknown`
Rust target, which requires `rustup` and a network fetch this sandbox does
not have. On your own machine, with internet access:

```
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd engine
wasm-pack build --target web --out-dir ../web/src/wasm
```

That `--out-dir` places the generated `obfuscator_engine.js`,
`obfuscator_engine_bg.wasm`, and `obfuscator_engine.d.ts` directly inside
`web/src/wasm/`, overwriting the placeholder stub that is there now (the
stub exists only so the frontend type-checks and gives a clear error before
you've built the real thing).

## Running the frontend

```
cd web
npm install
npm run dev
```

`npm run build` (`tsc --noEmit && vite build`) produces a static,
zero-backend bundle in `web/dist/`. The frontend was built and typechecked
in this environment, and its dev server was smoke-tested serving the app
successfully, with the placeholder wasm stub in place; once you run the
`wasm-pack` command above, the engine wiring needs no code changes.

## Continuous integration

`.github/workflows/ci.yml` runs on every push and pull request to `main`:
one job builds and tests the Rust engine natively (`cargo build`,
`cargo test`, `cargo build --release`), and a second job installs and
builds the frontend (`npm ci && npm run build`). It deliberately does not
attempt a `wasm-pack` build, since GitHub's hosted runners have full
internet access and could install the wasm32 target, but keeping CI scoped
to what this repository's own tests actually verify avoids a CI job that
depends on wasm-pack's own release infrastructure being up.

## Repository structure

```
code-obfuscator/
  Cargo.toml                workspace manifest
  README.md
  LICENSE
  .gitignore
  .github/
    workflows/
      ci.yml                 builds + tests engine and web on push/PR
  engine/
    Cargo.toml               crate manifest (cdylib + rlib)
    src/
      lib.rs                  module wiring and `parse` entry point
      token.rs                Token and TokenKind
      lexer.rs                source text -> token stream
      ast.rs                  AST node types (Serialize for JSON export)
      parser.rs               recursive-descent parser
      codegen.rs               AST -> JS source, precedence-aware
      error.rs                 Diagnostic (line/column aware)
      metrics.rs               byte size and Shannon entropy
      bridge.rs                wasm-bindgen entry point: obfuscate()
      passes/
        mod.rs                 PassOptions and the ordered pipeline
        mangle.rs
        strings.rs
        constants.rs
        deadcode.rs
        flatten.rs
        rng.rs                 deterministic xorshift32
    tests/
      parser_tests.rs
      codegen_tests.rs
      semantic_equivalence.rs  runs node to verify behavioral equivalence
    examples/
      demo.rs                  cargo run --example demo
  web/
    package.json
    tsconfig.json
    vite.config.ts
    index.html
    src/
      main.ts                   editors, toggles, tabs, pipeline, metrics
      obfuscator.ts              typed wrapper around the wasm module
      presets.ts                 the three built-in examples
      ast-diff.ts                 line-level LCS diff for the AST tab
      sandbox.ts                  spawns a worker per run, enforces a timeout
      sandbox-worker.ts            executes code, exposes print()
      style.css                   dark workbench theme
      wasm/
        obfuscator_engine.d.ts     type declarations matching wasm-pack output
        obfuscator_engine.js       placeholder; replaced by wasm-pack
```

## Publishing

Push this repository to GitHub, then either link to it from your profile
README or deploy `web/dist/` (after running `wasm-pack build` and
`npm run build`) to GitHub Pages, Netlify, or Vercel — it is a fully static
bundle with no backend to host.

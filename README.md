# Code Obfuscator and AST Inspector

A browser-based JavaScript obfuscator and AST inspector. The entire
transformation engine is written in Rust, compiled to WebAssembly, and runs
client-side with no backend — your code never leaves your browser.

## How it works

**Using it:** paste or type JavaScript into the left-hand editor, tick
whichever of the five obfuscation passes you want, and the right-hand pane
shows the obfuscated result, an AST diff, and an execution-output tab that
actually runs both versions and confirms they behave identically. Copy the
obfuscated code out and use it in place of your original source.

**Under the hood**, a single pipeline runs entirely inside your browser:

```
your JavaScript
      |
      v
   Lexer           breaks the source into tokens (keywords, numbers,
      |            strings, symbols)
      v
   Parser          builds an AST, a tree describing the code's structure
      |
      v
Obfuscation passes rewrite the AST: rename identifiers, hide strings behind
      |            a decoder, disguise numbers as arithmetic, inject fake
      |            branches, scramble control flow into a dispatcher
      v
Code generator     turns the transformed AST back into real JavaScript text
      |
      v
obfuscated JavaScript
```

All of this logic is written once, in Rust, compiled to a WebAssembly
binary, and called directly from the page's TypeScript — there is no
server involved at any point.

**Important limitation:** the parser only understands a deliberately
restricted subset of JavaScript (see below). It does not yet handle member
access (`.length`, `.map()`), arrays, objects, classes, arrow functions, or
`import`/`export`. Pasting in a typical file from a real, existing project
will likely fail to parse rather than silently obfuscate it. This is a
fully working, tested prototype of the technique end to end — not yet a
general drop-in tool for arbitrary production code.

## Getting started

**Prerequisites:**
- [Rust](https://rustup.rs) — on Windows, the installer will likely also
  need the **Microsoft C++ Build Tools** (the "Desktop development with
  C++" workload); it'll prompt you if so. If `cargo build` later fails
  with `linker 'link.exe' not found`, this is the fix.
- [Node.js](https://nodejs.org) (includes npm)
- `wasm-pack` — install with `npm install -g wasm-pack` (the old
  one-line installer script at rustwasm.github.io is dead; this is the
  current reliable method)

**Steps, in order, from the repository root:**

```
rustup target add wasm32-unknown-unknown

cd engine
cargo build
cargo test
wasm-pack build --target web --out-dir ../web/src/wasm

cd ../web
npm install
npm run dev
```

Open the local URL it prints (typically `http://localhost:5173/`). That's
it — `cargo test` runs 36 automated tests (including ones that actually
execute original vs. obfuscated code in Node.js and check for identical
output), and `wasm-pack build` produces the real compiled engine that the
frontend loads.

## Architecture

- `engine/` — the Rust crate above: lexer, parser, AST, code generator,
  the five passes, and the WebAssembly bridge, compiled via `wasm-pack`.
- `web/` — the Vite + TypeScript frontend workbench. Plain TypeScript and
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
  table.
- **Constant obfuscation** (`constants.rs`) — replaces integer literals
  with an equivalent arithmetic identity (XOR-mask, offset add/subtract, or
  shift-based), chosen with a seeded deterministic RNG so builds are
  reproducible.
- **Dead code injection** (`deadcode.rs`) — inserts `if` branches with an
  opaque-false numeric predicate at random positions throughout the AST.
- **Control-flow flattening** (`flatten.rs`) — rewrites each function body
  into a `_state` dispatcher driven by a `while` loop and an if/else-if
  chain. Top-level `let`/`const`/`var` declarations are hoisted so later
  cases can still see them; `const` is downgraded to `let`.

## Known limitations

- **No member access, arrays, objects, or arrow functions** — see "How it
  works" above.
- **String-decoder and dead-code boilerplate are raw text, not AST nodes**;
  they are never re-parsed by the engine, just hand-verified JavaScript
  emitted directly into the output.
- **Control-flow flattening only rewrites a function's own top-level
  statement list**, not recursively into nested blocks.
- **Nested function declarations placed inside a flattened branch** change
  from function-scoped hoisting to block-scoped — a subtle edge case real
  obfuscators share.

## Continuous integration

`.github/workflows/ci.yml` runs on every push and pull request to `main`:
one job builds and tests the Rust engine natively, a second builds the
frontend.

## Repository structure

```
code-obfuscator/
  Cargo.toml                workspace manifest
  README.md
  LICENSE
  .gitignore
  .github/workflows/ci.yml
  engine/
    Cargo.toml
    src/
      lib.rs  token.rs  lexer.rs  ast.rs  parser.rs  codegen.rs
      error.rs  metrics.rs  bridge.rs
      passes/  mod.rs  mangle.rs  strings.rs  constants.rs
               deadcode.rs  flatten.rs  rng.rs
    tests/    parser_tests.rs  codegen_tests.rs  semantic_equivalence.rs
    examples/ demo.rs
  web/
    package.json  tsconfig.json  vite.config.ts  index.html
    src/
      main.ts  obfuscator.ts  presets.ts  ast-diff.ts
      sandbox.ts  sandbox-worker.ts  style.css
      wasm/  obfuscator_engine.js  obfuscator_engine_bg.wasm  (and friends)
```

## Publishing

Already pushed to GitHub. To deploy a live, clickable demo: after running
`wasm-pack build` and `npm run build`, deploy `web/dist/` to GitHub Pages,
Netlify, or Vercel — it is a fully static bundle with no backend to host.

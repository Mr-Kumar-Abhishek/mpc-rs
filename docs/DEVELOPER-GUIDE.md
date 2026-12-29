# Developer Guide — `micro-parser-combinators-rust` (`mpc-rs`)

This guide covers the internal architecture, new combinator APIs, testing workflow, and contribution guidelines for `mpc-rs`.

## 1. Architecture Overview

`mpc-rs` is a single-crate (`src/lib.rs`), zero-dependency Rust parser combinator library ported from C `mpc`:

| Component | Purpose |
|-----------|---------|
| `MpcState` | Tracks byte/char `pos`, 0-based `row`, and `col` across UTF-8 input. |
| `MpcInput<'a>` | Cursor over `&'a str` with `peek()`, `advance()`, and `remaining()`. |
| `MpcParser` / `MpcParserType` | Core combinator AST (`Any`, `Char`, `Range`, `OneOf`, `NoneOf`, `Satisfy`, `String`, `And`, `AndFn`, `Or`, `Many`, `Many1`, `Count`, `SepBy`, `SepBy1`, `Not`, `Apply`, `Ref`, `Tag`, `Root`). |
| `MpcAst` | Tagged syntax tree with `state` (start), `end_state` (end), `span()`, `contents`, and `children`. |
| `TypedParser<T>` | Closure-backed generic parser wrapper avoiding `Box<dyn Any>` downcasting. |
| `mpca_lang` / `mpca_lang_contents` | Declarative BNF-like grammar DSL wiring `mpc_new` forward references via `mpc_define`. |

## 2. Enhancement APIs (`#1`–`#7`)

### Recursive Grammars (`mpc_new` / `mpc_define`, #1)
```rust
let expr = mpc_new("expr");
let atom = mpc_or(vec![mpc_between(mpc_sym("("), mpc_sym(")"), expr.clone()), mpc_tok(mpc_digits())]);
mpc_define(&expr, mpc_and(vec![atom.clone(), mpc_many(mpc_and(vec![mpc_sym("+"), atom], mpcf_strfold), mpcf_strfold)], mpcf_strfold)).unwrap();
```

### Declarative Grammar DSL (`mpca_lang`, #2)
```rust
let number = mpc_new("number");
let expr = mpc_new("expr");
mpca_lang(
    "number : /[0-9]+/ ; expr : <number> (\"+\" <number>)* ;",
    &[("number", &number), ("expr", &expr)],
).unwrap();
```

### Prefix Cursor & Span Tracking (`mpc_parse_prefix`, #3 & `MpcAst::span`, #7)
- `mpc_parse_prefix(filename, input, &parser)` returns `Result<MpcPrefixMatch<'a>, MpcErr>` with `val`, `start`, `end`, and `rest: &'a str`.
- `ast.span()` returns `(ast.state, ast.end_state)`.

### Token Helpers, Negative Lookahead & Comments (#4, #6)
- `mpc_not(p)`: zero-width negative lookahead.
- `mpc_between(open, close, inner)`, `mpc_tok(p)`, `mpc_sym(s)`.
- `mpc_line_comment(prefix)`, `mpc_block_comment(open, close)`, `mpc_trivia(comments)`, `mpc_tok_with(p, trivia)`.

### Closure Folds & `TypedParser<T>` (#5)
- `mpc_apply(p, |val| ...)` and `mpc_and_fn(ps, |n, xs| ...)`.
- `TypedParser::<String>::from_mpc(mpc_tok(mpc_digits())).map(|s| s.parse::<i64>().unwrap())`.

## 3. Build, Test & Documentation Commands

```bash
cargo test                          # Run all 28 unit tests + 5 perf tests
cargo test --test perf_2000_lines   # Run 2,000-line scaling benchmarks
cargo doc --no-deps                 # Build Rustdoc API documentation
cargo run --example simple_test     # Run smoke example
```

## 4. Contribution Checklist
1. Follow TDD: add failing unit tests in `src/lib.rs` (`mod tests`) before implementing a new combinator.
2. Preserve backwards compatibility for all existing `mpc_*`, `mpcf_*`, and `mpca_*` functions.
3. Ensure `cargo test` and `cargo doc --no-deps` pass with zero errors before pushing.

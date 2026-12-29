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

## 3. Enhancement APIs (`#8`–`#13`)

### Case-Insensitive Strings & Boundary Keywords (#8)
- `mpc_istring("valof")`: ASCII-case-insensitive literal match returning the original slice.
- `mpc_keyword("let")` / `mpc_ikeyword("SWITCHON")`: keyword match enforcing a non-identifier boundary (`!([A-Za-z0-9_])`).

### Configurable Escape Literals (#9)
- `mpc_string_lit_with('"', '*')` and `mpc_char_lit_with('\'', '*')`: support custom escape characters (such as BCPL's `*N`, `*"`, `**`).

### Streaming Cursor API (#10)
- `mpc_parse_input(&mut input, &parser)` returns `Result<MpcInputMatch, MpcErr>` while preserving `row`/`col`/`pos` across calls on a shared `MpcInput`.

### Non-Backtracking Cut / Expect (#11)
- `mpc_cut(p)` and `mpc_expect(p, msg)` set `MpcErr::fatal = true`, preventing `mpc_or`, `mpc_many`, and `mpc_many1` from silently backtracking (also used in `mpc_block_comment`).

### Precedence-Climbing / Pratt Expressions (#12)
```rust
let expr = PrattParser::new(atom)
    .prefix(mpc_sym("-"), 5, |x| -x)
    .postfix(mpc_sym("!"), 6, |x| x * 10)
    .infix_left(mpc_sym("+"), 1, |a, b| a + b)
    .infix_right(mpc_sym("^"), 3, |a, b| a.pow(b as u32))
    .build();
```

### Unsigned & Custom Radix Literals (#13)
- `mpc_uint()` (`[0-9]+`, no `+-`), `mpc_bin()` (`0b`/`0B`), and `mpc_radix("#X", 16)` / `mpc_radix("#", 8)`.

## 4. Build, Test & Documentation Commands

```bash
cargo test                          # Run all 34 unit tests + 5 perf tests
cargo test --test perf_2000_lines   # Run 2,000-line scaling benchmarks
cargo doc --no-deps                 # Build Rustdoc API documentation
cargo run --example simple_test     # Run smoke example
```

## 5. Contribution Checklist
1. Follow TDD: add failing unit tests in `src/lib.rs` (`mod tests`) before implementing a new combinator.
2. Preserve backwards compatibility for all existing `mpc_*`, `mpcf_*`, and `mpca_*` functions.
3. Ensure `cargo test` and `cargo doc --no-deps` pass with zero errors before pushing.

# lisp-rs

A mini Lisp interpreter written in Rust, implementing a subset of Common Lisp/Scheme-like syntax with lexical scoping, closures, and an interactive REPL.

## Overview

This project is a symbolic expression (S-expression) evaluator that follows the Eval-Apply cycle paradigm. It provides a complete Lisp interpreter with:

- **S-expression parsing and evaluation**
- **Basic data types**: numbers, booleans, strings, symbols, lists
- **Lexical scoping with closures**
- **Special forms**: `quote`, `if`, `define`, `lambda`, `set!`
- **Primitive functions**: arithmetic, list operations, comparison
- **Interactive REPL** with line editing and command history

## Features

### Data Types

| Type | Description | Examples |
|------|-------------|----------|
| Number | f64 floating-point | `42`, `3.14` |
| Boolean | Logical constants | `#t`, `#f` |
| String | UTF-8 text literals | `"hello"` |
| Symbol | Identifiers | `foo`, `+`, `my-var` |
| List | Ordered sequence | `(1 2 3)`, `(a b c)` |
| Nil | Empty list | `()` |

### Special Forms

- **`quote`** - Return expression unevaluated: `'(a b c)` or `(quote a)`
- **`if`** - Conditional evaluation: `(if condition then-expr else-expr)`
- **`define`** - Variable/function binding: `(define x 10)` or `(define (add a b) (+ a b))`
- **`lambda`** - Create closures: `(lambda (x y) (+ x y))`
- **`set!`** - Update existing binding: `(set! x 50)`

### Primitive Functions

**Arithmetic:**
- `+` - Addition (variadic)
- `-` - Subtraction (variadic)
- `*` - Multiplication (variadic)
- `/` - Division (variadic)

**Comparison:**
- `=` - Numeric equality
- `<` - Less than
- `>` - Greater than
- `<=` - Less than or equal
- `>=` - Greater than or equal

**List Operations:**
- `car` - First element
- `cdr` - Rest of list
- `cons` - Construct list cell
- `list` - Create list from arguments
- `null?` - Check if nil
- `list?` - Check if proper list

**Type Predicates:**
- `number?` - Is numeric?
- `symbol?` - Is symbol?
- `string?` - Is string?
- `boolean?` - Is boolean?
- `procedure?` - Is callable?

### Environment Model

- **Lexical scoping**: Variables resolved based on source code position
- **Closures**: Capture environment at definition time
- **Hierarchical lookup**: Parent frame lookup follows lexical hierarchy
- **Memory management**: Uses `Rc<RefCell<Env>>` with `Weak` parent references

## Usage

### Running the REPL

```bash
cargo run
```

```
lisp-rs - A mini Lisp interpreter
Type (exit) or Ctrl+D to quit.

> (+ 1 2 3)
6
> (define add (lambda (x y) (+ x y)))
> (add 10 20)
30
> (define x 10)
> (define add-x (lambda (y) (+ x y)))
> (add-x 5)
15
> (exit)
Goodbye!
```

### Using as a Library

```rust
use lisp_rs::{eval, register_primitives, Env};
use std::cell::RefCell;
use std::rc::Rc;

let mut base_env = Env::default();
register_primitives(&mut base_env);
let env = Rc::new(RefCell::new(base_env));

let result = eval("(+ 1 2 3)", &env);
assert_eq!(result.unwrap().to_string(), "6");
```

### Programmatic Parsing

```rust
use lisp_rs::parse;

let value = parse("(+ 1 2 3)").unwrap();
// Value::List(vec![...])
```

## Project Structure

```
src/
├── lib.rs           # Library interface and exports
├── main.rs          # Binary entry point (REPL)
├── error.rs         # Error types (LispError enum)
├── value.rs         # Value and Lambda type definitions
├── lexer.rs         # Tokenization
├── parser.rs        # AST construction
├── eval.rs          # Evaluation logic (Eval-Apply cycle)
├── env.rs           # Environment management
└── repl.rs          # Interactive REPL
```

## Building

```bash
# Build in development mode
cargo build

# Build in release mode
cargo build --release

# Run tests
cargo test

# Run with specific log level
RUST_LOG=debug cargo run
```

## Test Results

All 17 unit tests pass, covering:
- Lexer tokenization (parens, numbers, symbols, strings, booleans, quotes, comments)
- Parser AST construction (atoms, lists, nested structures, quote transformation)
- Doc tests for library usage

```bash
$ cargo test
running 17 tests
test lexer::tests::test_booleans ... ok
test lexer::tests::test_comment ... ok
test lexer::tests::test_numbers ... ok
test lexer::tests::test_parens ... ok
test lexer::tests::test_quote ... ok
test lexer::tests::test_string ... ok
test lexer::tests::test_symbols ... ok
test lexer::tests::test_whitespace ... ok
test parser::tests::test_parse_bool ... ok
test parser::tests::test_parse_empty_list ... ok
test parser::tests::test_parse_list ... ok
test parser::tests::test_parse_nested_list ... ok
test parser::tests::test_parse_nested_quote ... ok
test parser::tests::test_parse_number ... ok
test parser::tests::test_parse_quote ... ok
test parser::tests::test_parse_string ... ok
test parser::tests::test_parse_symbol ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## Examples

### Arithmetic

```lisp
(+ 1 2 3)           ; => 6
(- 10 3 2)          ; => 5
(* 2 3 4)           ; => 24
(/ 10 2)            ; => 5
```

### List Operations

```lisp
(car '(1 2 3))      ; => 1
(cdr '(1 2 3))      ; => (2 3)
(cons 1 '(2 3))     ; => (1 2 3)
(list 1 2 3)        ; => (1 2 3)
(null? '())         ; => #t
(null? '(1))        ; => #f
```

### Conditionals

```lisp
(if #t 1 2)         ; => 1
(if #f 1 2)         ; => 2
(if #t "yes" "no")  ; => "yes"
```

### Closures and Scoping

```lisp
(define add (lambda (x y) (+ x y)))
(add 10 20)         ; => 30

(define x 10)
(define add-x (lambda (y) (+ x y)))
(add-x 5)           ; => 15

(set! x 50)
(add-x 5)           ; => 55
```

### Quote

```lisp
'(a b c)            ; => (a b c)
(quote (+ 1 2))     ; => (+ 1 2)
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `rustyline` | REPL line editing and command history |
| `thiserror` | Error type derivation |
| `home` | Home directory detection for history file |

## Future Enhancements

The following features are identified for future implementation:

- Tail Call Optimization (trampoline pattern)
- Full macro system with quasiquote
- User-defined macros
- Additional data types (vectors, hash tables)
- File I/O operations
- REPL colorization
- Multi-line comments (`#| ... |#`)
- Read-time evaluation (`,` and `,@`)

## License

MIT

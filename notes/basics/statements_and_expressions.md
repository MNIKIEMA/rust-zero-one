# Statements and Expressions

- An **expression** produces a value: `x + 1`, `if`, `match`, a block.
- A **statement** performs an action and gives no usable value: `let x = 5;`, `x + 1;`.
- A `;` turns an expression into a statement by discarding its value.

```rust
let x = 5;
x + 1;              // computes 6, then discards it
println!("{x}");    // prints 5
let y = x + 1;      // keeps the result: y is 6
```

## `x + 1` vs `x += 1`

| | Changes `x`? | Value it produces |
|---|---|---|
| `x + 1` | No | The new number |
| `x += 1` | Yes, and `x` must be `mut` | `()`, similar to Python's `None` |

## Two separate checks

### 1. Semicolon: does a line in the middle of a block end with `;`?

The rule depends on where the line is, not which operator it uses. Only the last expression in a block can leave out the `;`.

```rust
fn increment() {
    let mut x = 1;
    x += 1;             // middle: needs the semicolon
    println!("{x}");
    x += 1              // last: allowed, the block's value is ()
}
```

### 2. Return type: does the last line's value match the type after `->`?

A block's value comes from its last expression. If the block ends with a statement, its value is `()`.

```rust
fn add_one(x: i32) -> i32 {
    x + 1               // returns x + 1
}

// Error: expected i32, found ()
fn broken_compound(mut x: i32) -> i32 {
    x += 1
}

// Error: the semicolon discards the value, so the block's value is ()
fn broken_semicolon(x: i32) -> i32 {
    x + 1;
}

// Works: x += 1 is in the middle, and x is the last line
fn add_one_mut(mut x: i32) -> i32 {
    x += 1;
    x
}
```

## Differences from Python

- In Python, `;` only separates statements on the same line. In Rust, it ends a statement and discards the value.
- In Python, `if` is a statement, with a separate conditional expression. In Rust, `if` is an expression you can assign directly:

```rust
let label = if x > 0 { "positive" } else { "negative" };
```

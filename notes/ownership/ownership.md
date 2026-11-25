In most programming languages, data is stored in two places: the call stack and the heap.
What do they do?

- Stack: fixed-size values known at compile time, such as function locals. They are freed automatically when the function returns.
- Heap: data whose size is only known at runtime or can grow, such as a `Vec` or `String`. In Rust, it is freed when its owner is dropped.

A `Vec` lives in both places: the `Vec` value itself (pointer, length, capacity) is on the stack, the elements are on the heap.
`Vec::with_capacity(n)` only reserves heap space up front; the elements are still on the heap.

```text
stack (the Vec value)        heap (the buffer)
┌──────────┐
│ ptr ─────┼──────────────▶ [ 1 | 5 | 6 | _ | _ ]
│ len = 3  │
│ cap = 5  │
└──────────┘
```

For elements on the stack, use an array `[T; N]`: its size is known at compile time and it can't grow.

## Ownership

In Rust, every value has one owner at a time. When the owner goes out of scope, the value is dropped: its destructor runs
(the `Drop` trait in Rust) and any heap memory is freed. No garbage collection like Python.

```rust
let x = vec![1, 5, 6];
let y = x; // ownership moves to y and we can no longer access x
// println!("{:?}", x); // ❌ Compile error: value used after move
println!("{:?}", y); // ✅ [1, 5, 6]
// when y goes out of scope, for example closing }, the Vec is destroyed
```

Not every assignment moves:

- Values are moved for types that don't implement the `Copy` trait: `Vec` and `String`
- Types such as `i32`, `f64`, and `bool` implement the `Copy` trait and `x` will still be usable because it's copied.
- Rule of thumb: if copying the value's bytes gives you a complete, independent value, it can be `Copy`.
  Types that own heap memory (`String`, `Vec`, `Box`) can't, since a bitwise copy would mean two owners freeing the same memory.

To keep both usable, we can create a new separate value by cloning it explicitly and the new variable owns that copy.

## Borrowing

Borrowing a value gives temporary access to the value without taking ownership, and the value will not be dropped
while we are accessing or mutating it. Rules of borrowing:

- The owner keeps ownership. The compiler ensures a reference never outlives its value
- At any time, we can have **either many** `&T` or **exactly one** `&mut T`, never both

## Borrowing and Types

### Str and String

`str` is used to talk about sequence of **UTF-8 bytes**, so it is the string data itself of **unknown length**. The compiler does not know its size, so it can't put it in a plain variable.  
So, using `let x: str = "yes";` is not allowed in Rust because Rust does not know what to allocate for it at compilation. We should use `let x: &str = "yes"` because it has a reference and the size. Under the hood, `let x = "yes"` is String Literal and its data lives in the binary, so its type is `&'static str` and the size is known at compile time.

`String` owns its values and it can grow on the heap. So `let x_string: String = String::from("yes")` is allowed and we can use directly `&x_string` to borrow it.

Rule of thumb: Using `&str` in function args and we can pass `&String`. We can return `String` when the caller need to own the returned value.

Under the hood:

- The compiler adds the `Sized` trait to types with known size at compile time.
- `str` and `[T]` are not `Sized`, so they live behind a pointer (`&str`, `&[T]`, `Box<str>`)

### Slice and Vec

It is the same concept as before, `slice` just represents data and we use `&[T]` to get a reference and its size. `Vec` on the other hand owns its value and can grow.

Why &str and &[T] are better for parameters types?

- They accept `&String`/`&Vec`, literals, and sub-slices.
- Rust turns `&String` into `&str` and `&Vec<T>` into `&[T]` using the deref coercion mechanism.

## TODO

To cover:

- [ ] Moves into and out of functions (passing by value moves; returning gives ownership back)
- [ ] `clone()` example; `Copy` vs `Clone` (every `Copy` type is `Clone`, `Copy` is automatic, `clone()` is explicit and may allocate)
- [ ] `&mut`: needs `let mut`; example breaking the one-`&mut` rule
- [ ] Borrows end at the reference's last use, not at the closing `}`
- [ ] Loops: `for x in v` (moves) vs `&v` vs `&mut v`
- [ ] Slicing syntax `&s[0..3]`, `&v[1..]`; string slice positions count bytes, so a cut inside a character panics
- [ ] Dangling references (returning `&` to a local) → lead-in to `lifetime.md`

## References

- [Stack and Heap](https://mojolang.org/docs/manual/values/)

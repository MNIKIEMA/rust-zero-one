In most programming languages, data is stored in two places: the call stack and the heap.
What do they do?

- Stack: fixed-size values known at compile time, such as function locals. They are freed automatically when the function returns.
- Heap: data whose size is only known at runtime or can grow, such as a `Vec` or `String`. In Rust, it is freed when its owner is dropped.

A `Vec` lives in both places: the `Vec` value itself (pointer, length, capacity) is on the stack, the elements are on the heap.
`Vec::with_capacity(n)` only reserves heap space up front; the elements are still on the heap.

```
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


## References

- [Stack and Heap](https://mojolang.org/docs/manual/values/)

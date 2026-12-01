# Traits

A trait in Rust is an abstract interface that describes what a type can do, not how it does it. You decide on the interface first (the signatures of the methods), and each type gives its own implementation.

Traits are how Rust does polymorphism: one piece of code can work with values of different types, and each type behaves in its own way.

You can get static polymorphism from generics or `impl Trait`:

```rust
fn print_area(s: &impl Shape) { println!("{}", s.area()); }
```

The compiler generates a separate copy of `print_area` for each type you call it with. This is called monomorphization.
Each call uses one concrete type that's known at compile time, with no runtime cost.

Or you can get dynamic polymorphism from `dyn Trait`:

```rust
let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
for s in &shapes { println!("{}", s.area()); }
```

The concrete type is only known at runtime. Each `dyn Shape` carries a pointer to a vtable, a table of its methods, and the right method is
looked up when it's called. Use this when you need different types mixed in one collection.

In OOP languages like Java and Python, polymorphism comes from subclasses overriding the methods of a parent class. In Rust, you get
shared behavior by implementing traits, not by inheriting from a parent.

## To cover

- [ ] Defining a trait: required methods and default methods
- [ ] `impl Trait for Type`
- [ ] Orphan rule: you must own the trait or the type
- [ ] Standard traits: `Debug`, `Display`, `Clone`, `PartialEq`, `Default`, and `#[derive]`
- [ ] Traits as parameters: `&impl Trait`
- [ ] Trait bounds: `fn f<T: Trait>(x: T)` and `where` clauses
- [ ] Static vs dynamic dispatch: `impl Trait` vs `dyn Trait`, `Vec<Box<dyn Trait>>`
- [ ] Associated types: `Iterator`'s `type Item`

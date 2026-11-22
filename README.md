# rust-zero-one

Relearning Rust from the basics through small exercises, then applying it in projects.

## Layout

- `exercises/<topic>/`: one small program per concept (basics, ownership, ...)
- `notes/<topic>/`: what I had forgotten, written down while doing the exercises
- `notes/refresher-plan.md`: the topic order and progress
- `projects/`: larger projects built with what I relearned (`tfid-rs`: TF-IDF library)

## Running an exercise

Each exercise is a Cargo example declared in `Cargo.toml`:

```bash
cargo run --example pattern-matching
```

## License

Apache 2.0, see [LICENSE](LICENSE).

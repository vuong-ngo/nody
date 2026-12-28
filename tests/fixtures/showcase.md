# nody Showcase

A **lightweight**, *fast*, and ***keyboard-first*** terminal Markdown viewer with ~~bloat~~ `zero-unsafe` Rust.

## Core Elements

> Simplicity is prerequisite for reliability.
>> Keep every invariant testable without a real TTY.

- Fast cold startup
  - Panic-safe RAII terminal guard
    - Clean exit on `q`, `Esc`, and `Ctrl+C`
- Deterministic snapshot testing

1. Load UTF-8 file
2. Render styled lines
3. Scroll smoothly

### Task List

- [x] CLI parsing and error handling
- [x] Panic-safe TUI shell
- [x] Vim-style viewport scrolling
- [ ] Syntax highlighting (`v0.2.0`)

---

#### Code Example

```rust
fn main() {
    println!("Hello from nody!");
}
```

##### Links

Read more at [Rust](https://www.rust-lang.org) or visit [https://example.com](https://example.com).

###### End of Showcase

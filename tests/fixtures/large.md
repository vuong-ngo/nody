# Large Document Fixture

This fixture exercises multi-page scrolling, progress percentage calculation, and dynamic resize re-wrapping across many sections.

## Section 01: Architecture Overview

`nody` separates CLI parsing, file loading, Markdown rendering, unidirectional state updates, and stateless TUI drawing into focused modules.

- Item 01.1: Parse CLI flags via `clap`
- Item 01.2: Validate regular readable UTF-8 files
- Item 01.3: Render styled lines deterministically
- Item 01.4: Clamp scroll offset across resize events

## Section 02: Terminal Lifecycle

> Always restore raw mode and leave the alternate screen on exit, error, or panic.

- Item 02.1: Install panic hook once via `std::sync::Once`
- Item 02.2: Implement `Drop` on `TerminalSession`
- Item 02.3: Provide explicit fallible `restore()`

## Section 03: Scrolling Semantics

1. Single-line step via `j` and `k`
2. Half-page step via `d` and `u`
3. Full-page step via `PageDown`, `Space`, and `PageUp`
4. Jump boundaries via `g` and `G`

## Section 04: Code Block Example

```rust
pub fn clamp_scroll(offset: usize, total: usize, height: usize) -> usize {
    let max_scroll = total.saturating_sub(height);
    offset.min(max_scroll)
}
```

## Section 05: Unicode & Wrapping

Tiếng Việt có dấu, ký tự Nhật Bản (日本語), và emoji (🚀) phải được đo bằng độ rộng hiển thị terminal thay vì độ dài byte để bảo đảm khung giao diện không bao giờ tràn viền.

- Item 05.1: Verify narrow viewport `40x12`
- Item 05.2: Verify standard viewport `80x24`
- Item 05.3: Verify wide viewport `120x40`

## Section 06: Task Checklist

- [x] CLI & UTF-8 loader
- [x] Panic-safe TUI shell
- [x] Viewport scrolling & resize
- [x] Core Markdown renderer
- [x] Fixture & snapshot test suite

## Section 07: Extended Lines

- Extended entry 01 for testing page navigation and bottom clamping
- Extended entry 02 for testing page navigation and bottom clamping
- Extended entry 03 for testing page navigation and bottom clamping
- Extended entry 04 for testing page navigation and bottom clamping
- Extended entry 05 for testing page navigation and bottom clamping
- Extended entry 06 for testing page navigation and bottom clamping
- Extended entry 07 for testing page navigation and bottom clamping
- Extended entry 08 for testing page navigation and bottom clamping
- Extended entry 09 for testing page navigation and bottom clamping
- Extended entry 10 for testing page navigation and bottom clamping
- Extended entry 11 for testing page navigation and bottom clamping
- Extended entry 12 for testing page navigation and bottom clamping
- Extended entry 13 for testing page navigation and bottom clamping
- Extended entry 14 for testing page navigation and bottom clamping
- Extended entry 15 for testing page navigation and bottom clamping
- Extended entry 16 for testing page navigation and bottom clamping
- Extended entry 17 for testing page navigation and bottom clamping
- Extended entry 18 for testing page navigation and bottom clamping
- Extended entry 19 for testing page navigation and bottom clamping
- Extended entry 20 for testing page navigation and bottom clamping
- Extended entry 21 for testing page navigation and bottom clamping
- Extended entry 22 for testing page navigation and bottom clamping
- Extended entry 23 for testing page navigation and bottom clamping
- Extended entry 24 for testing page navigation and bottom clamping
- Extended entry 25 for testing page navigation and bottom clamping
- Extended entry 26 for testing page navigation and bottom clamping
- Extended entry 27 for testing page navigation and bottom clamping
- Extended entry 28 for testing page navigation and bottom clamping
- Extended entry 29 for testing page navigation and bottom clamping
- Extended entry 30 for testing page navigation and bottom clamping

---

## Section 08: Conclusion

End of the large document fixture. All scroll bounds and resize invariants should hold cleanly at this final line.

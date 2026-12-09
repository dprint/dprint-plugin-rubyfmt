# wasm-libc

wasm32-unknown-unknown has no C standard library, so this is the small part of one that Prism (built by
`ruby-prism-sys`) uses, enough for a Wasm module with no imports:

- `include/` has the headers. `.cargo/config.toml` adds them to `C_INCLUDE_PATH`, which is how they
  reach Prism's C build and its bindgen run. That also reaches native C builds, so every header
  includes the real one (`#include_next`) for any other target
- `libc.c` has the string functions, `strtoul`, a `vsnprintf` for Prism's error messages, and
  `fprintf` and friends, which do nothing since there's nowhere to write. `build.rs` builds it for
  wasm32-unknown-unknown only
- `src/wasm_libc.rs` has `malloc`, `calloc`, `realloc` and `free` (on Rust's allocator) and `strtod`
  (on Rust's float parsing)
- `memcpy`, `memmove`, `memset`, `memcmp` and `strlen` come from Rust's compiler-builtins

A function Prism starts using that isn't here fails the Wasm build with an undefined symbol, rather
than becoming an import.

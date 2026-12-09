// minimal libc for building Prism for wasm32-unknown-unknown, see wasm-libc/README.md
#if !defined(__wasm32__) || defined(__wasi__) || defined(__EMSCRIPTEN__)
#include_next <strings.h>
#elif !defined(DPRINT_RUBYFMT_STRINGS_H)
#define DPRINT_RUBYFMT_STRINGS_H
#include <stddef.h>
#endif

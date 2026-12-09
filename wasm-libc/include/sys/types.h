// minimal libc for building Prism for wasm32-unknown-unknown, see wasm-libc/README.md
#if !defined(__wasm32__) || defined(__wasi__) || defined(__EMSCRIPTEN__)
#include_next <sys/types.h>
#elif !defined(DPRINT_RUBYFMT_SYS_TYPES_H)
#define DPRINT_RUBYFMT_SYS_TYPES_H
#include <stddef.h>
#include <stdint.h>
typedef long ssize_t;
typedef long long off_t;
#endif

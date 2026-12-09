// minimal libc for building Prism for wasm32-unknown-unknown, see wasm-libc/README.md
#if !defined(__wasm32__) || defined(__wasi__) || defined(__EMSCRIPTEN__)
#include_next <math.h>
#elif !defined(DPRINT_RUBYFMT_MATH_H)
#define DPRINT_RUBYFMT_MATH_H
#define HUGE_VAL __builtin_huge_val()
#define INFINITY __builtin_inff()
#define NAN __builtin_nanf("")
#define isinf(x) __builtin_isinf(x)
#define isnan(x) __builtin_isnan(x)
#endif

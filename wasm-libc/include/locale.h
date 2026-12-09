// minimal libc for building Prism for wasm32-unknown-unknown, see wasm-libc/README.md
#if !defined(__wasm32__) || defined(__wasi__) || defined(__EMSCRIPTEN__)
#include_next <locale.h>
#elif !defined(DPRINT_RUBYFMT_LOCALE_H)
#define DPRINT_RUBYFMT_LOCALE_H
struct lconv {
  char *decimal_point;
};
struct lconv *localeconv(void);
#endif

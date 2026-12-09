// minimal libc for building Prism for wasm32-unknown-unknown, see wasm-libc/README.md
#if !defined(__wasm32__) || defined(__wasi__) || defined(__EMSCRIPTEN__)
#include_next <stdlib.h>
#elif !defined(DPRINT_RUBYFMT_STDLIB_H)
#define DPRINT_RUBYFMT_STDLIB_H
#include <stddef.h>
void *malloc(size_t size);
void *calloc(size_t count, size_t size);
void *realloc(void *ptr, size_t size);
void free(void *ptr);
_Noreturn void abort(void);
_Noreturn void exit(int status);
double strtod(const char *s, char **end);
unsigned long strtoul(const char *s, char **end, int base);
#endif

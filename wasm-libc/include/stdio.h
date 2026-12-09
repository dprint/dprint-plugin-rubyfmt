// minimal libc for building Prism for wasm32-unknown-unknown, see wasm-libc/README.md
#if !defined(__wasm32__) || defined(__wasi__) || defined(__EMSCRIPTEN__)
#include_next <stdio.h>
#elif !defined(DPRINT_RUBYFMT_STDIO_H)
#define DPRINT_RUBYFMT_STDIO_H
#include <stdarg.h>
#include <stddef.h>
typedef struct dprint_rubyfmt_file FILE;
extern FILE *const stdout;
extern FILE *const stderr;
#define stdout stdout
#define stderr stderr
int fprintf(FILE *stream, const char *format, ...);
int fputs(const char *s, FILE *stream);
int fputc(int c, FILE *stream);
size_t fwrite(const void *buffer, size_t size, size_t count, FILE *stream);
void perror(const char *s);
int printf(const char *format, ...);
int snprintf(char *buffer, size_t size, const char *format, ...);
int vsnprintf(char *buffer, size_t size, const char *format, va_list args);
#endif

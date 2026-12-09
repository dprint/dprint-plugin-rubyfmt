// The parts of the C standard library that Prism uses, for wasm32-unknown-unknown,
// which has no libc. The allocator and strtod are in src/wasm_libc.rs, and
// memcpy, memmove, memset, memcmp and strlen come from Rust's compiler-builtins.

#include <ctype.h>
#include <errno.h>
#include <limits.h>
#include <locale.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>

int errno = 0;

// there is nowhere to write output, so these only exist for Prism's
// out of memory and debug logging paths, which write to stderr
FILE *const stdout = NULL;
FILE *const stderr = NULL;

int fprintf(FILE *stream, const char *format, ...) {
  (void)stream;
  (void)format;
  return 0;
}

int fputs(const char *s, FILE *stream) {
  (void)s;
  (void)stream;
  return 0;
}

int fputc(int c, FILE *stream) {
  (void)stream;
  return c;
}

size_t fwrite(const void *buffer, size_t size, size_t count, FILE *stream) {
  (void)buffer;
  (void)size;
  (void)stream;
  return count;
}

void perror(const char *s) {
  (void)s;
}

int printf(const char *format, ...) {
  (void)format;
  return 0;
}

_Noreturn void abort(void) {
  __builtin_trap();
}

_Noreturn void exit(int status) {
  (void)status;
  __builtin_trap();
}

struct lconv *localeconv(void) {
  static struct lconv lconv = {.decimal_point = "."};
  return &lconv;
}

void *memchr(const void *s, int c, size_t n) {
  const unsigned char *p = s;
  for (size_t i = 0; i < n; i++) {
    if (p[i] == (unsigned char)c) {
      return (void *)(p + i);
    }
  }
  return NULL;
}

int strcmp(const char *a, const char *b) {
  while (*a && *a == *b) {
    a++;
    b++;
  }
  return (unsigned char)*a - (unsigned char)*b;
}

int strncmp(const char *a, const char *b, size_t n) {
  for (; n > 0; n--, a++, b++) {
    if (*a != *b || *a == '\0') {
      return (unsigned char)*a - (unsigned char)*b;
    }
  }
  return 0;
}

char *strchr(const char *s, int c) {
  for (;; s++) {
    if (*s == (char)c) {
      return (char *)s;
    }
    if (*s == '\0') {
      return NULL;
    }
  }
}

unsigned long strtoul(const char *s, char **end, int base) {
  const char *p = s;
  while (isspace((unsigned char)*p)) {
    p++;
  }
  bool negative = false;
  if (*p == '+' || *p == '-') {
    negative = *p == '-';
    p++;
  }
  if ((base == 0 || base == 16) && p[0] == '0' && (p[1] == 'x' || p[1] == 'X') && isxdigit((unsigned char)p[2])) {
    p += 2;
    base = 16;
  } else if (base == 0) {
    base = p[0] == '0' ? 8 : 10;
  }

  const char *digits_start = p;
  unsigned long value = 0;
  bool overflow = false;
  for (;; p++) {
    int digit;
    if (isdigit((unsigned char)*p)) {
      digit = *p - '0';
    } else if (isalpha((unsigned char)*p)) {
      digit = tolower((unsigned char)*p) - 'a' + 10;
    } else {
      break;
    }
    if (digit >= base) {
      break;
    }
    if (value > (ULONG_MAX - (unsigned long)digit) / (unsigned long)base) {
      overflow = true;
    } else {
      value = value * (unsigned long)base + (unsigned long)digit;
    }
  }

  if (end != NULL) {
    *end = (char *)(p == digits_start ? s : p);
  }
  if (overflow) {
    errno = ERANGE;
    return ULONG_MAX;
  }
  return negative ? -value : value;
}

int snprintf(char *buffer, size_t size, const char *format, ...) {
  va_list args;
  va_start(args, format);
  int result = vsnprintf(buffer, size, format, args);
  va_end(args);
  return result;
}

// writes to the buffer while counting everything, like snprintf does when the
// output doesn't fit
typedef struct {
  char *buffer;
  size_t size;
  size_t length;
} output_t;

static void output_char(output_t *output, char c) {
  if (output->length + 1 < output->size) {
    output->buffer[output->length] = c;
  }
  output->length++;
}

static void output_padding(output_t *output, char c, int count) {
  for (int i = 0; i < count; i++) {
    output_char(output, c);
  }
}

static void output_field(output_t *output, const char *text, size_t length, int width, bool left_align, char pad) {
  int padding = width > (int)length ? width - (int)length : 0;
  if (!left_align) {
    output_padding(output, pad, padding);
  }
  for (size_t i = 0; i < length; i++) {
    output_char(output, text[i]);
  }
  if (left_align) {
    output_padding(output, ' ', padding);
  }
}

static void output_integer(output_t *output, unsigned long long value, bool negative, unsigned base, bool uppercase,
                           int width, int precision, bool left_align, bool zero_pad) {
  const char *digit_chars = uppercase ? "0123456789ABCDEF" : "0123456789abcdef";
  char digits[24];
  int length = 0;
  do {
    digits[length++] = digit_chars[value % base];
    value /= base;
  } while (value != 0);

  int zeros = precision > length ? precision - length : 0;
  int total = length + zeros + (negative ? 1 : 0);
  int padding = width > total ? width - total : 0;
  if (zero_pad && !left_align && precision < 0) {
    zeros += padding;
    padding = 0;
  }

  if (!left_align) {
    output_padding(output, ' ', padding);
  }
  if (negative) {
    output_char(output, '-');
  }
  output_padding(output, '0', zeros);
  while (length > 0) {
    output_char(output, digits[--length]);
  }
  if (left_align) {
    output_padding(output, ' ', padding);
  }
}

int vsnprintf(char *buffer, size_t size, const char *format, va_list args) {
  output_t output = {.buffer = buffer, .size = size, .length = 0};

  for (const char *p = format; *p != '\0'; p++) {
    if (*p != '%') {
      output_char(&output, *p);
      continue;
    }
    const char *specifier_start = p;
    p++;

    bool left_align = false;
    bool zero_pad = false;
    for (;; p++) {
      if (*p == '-') {
        left_align = true;
      } else if (*p == '0') {
        zero_pad = true;
      } else if (*p != '+' && *p != ' ' && *p != '#') {
        break;
      }
    }

    int width = 0;
    if (*p == '*') {
      width = va_arg(args, int);
      if (width < 0) {
        left_align = true;
        width = -width;
      }
      p++;
    } else {
      while (isdigit((unsigned char)*p)) {
        width = width * 10 + (*p++ - '0');
      }
    }

    int precision = -1;
    if (*p == '.') {
      p++;
      precision = 0;
      if (*p == '*') {
        precision = va_arg(args, int);
        p++;
      } else {
        while (isdigit((unsigned char)*p)) {
          precision = precision * 10 + (*p++ - '0');
        }
      }
    }

    // 0 = int, 1 = long, 2 = long long, 3 = size_t
    int length_kind = 0;
    if (*p == 'h') {
      p++;
      if (*p == 'h') {
        p++;
      }
    } else if (*p == 'l') {
      p++;
      length_kind = 1;
      if (*p == 'l') {
        p++;
        length_kind = 2;
      }
    } else if (*p == 'z' || *p == 't') {
      p++;
      length_kind = 3;
    } else if (*p == 'j') {
      p++;
      length_kind = 2;
    }

    switch (*p) {
    case 'd':
    case 'i': {
      long long value;
      switch (length_kind) {
      case 1:
        value = va_arg(args, long);
        break;
      case 2:
        value = va_arg(args, long long);
        break;
      case 3:
        value = va_arg(args, ssize_t);
        break;
      default:
        value = va_arg(args, int);
        break;
      }
      bool negative = value < 0;
      unsigned long long magnitude = negative ? 0ULL - (unsigned long long)value : (unsigned long long)value;
      output_integer(&output, magnitude, negative, 10, false, width, precision, left_align, zero_pad);
      break;
    }
    case 'u':
    case 'x':
    case 'X':
    case 'o': {
      unsigned long long value;
      switch (length_kind) {
      case 1:
        value = va_arg(args, unsigned long);
        break;
      case 2:
        value = va_arg(args, unsigned long long);
        break;
      case 3:
        value = va_arg(args, size_t);
        break;
      default:
        value = va_arg(args, unsigned int);
        break;
      }
      unsigned base = *p == 'u' ? 10 : *p == 'o' ? 8 : 16;
      output_integer(&output, value, false, base, *p == 'X', width, precision, left_align, zero_pad);
      break;
    }
    case 'p': {
      uintptr_t value = (uintptr_t)va_arg(args, void *);
      output_char(&output, '0');
      output_char(&output, 'x');
      output_integer(&output, value, false, 16, false, 0, -1, false, false);
      break;
    }
    case 'c': {
      char c = (char)va_arg(args, int);
      output_field(&output, &c, 1, width, left_align, ' ');
      break;
    }
    case 's': {
      const char *s = va_arg(args, const char *);
      if (s == NULL) {
        s = "(null)";
      }
      size_t length = 0;
      while ((precision < 0 || length < (size_t)precision) && s[length] != '\0') {
        length++;
      }
      output_field(&output, s, length, width, left_align, ' ');
      break;
    }
    case '%':
      output_char(&output, '%');
      break;
    default:
      // unsupported, so write it out as it was
      for (const char *c = specifier_start; c <= p && *c != '\0'; c++) {
        output_char(&output, *c);
      }
      if (*p == '\0') {
        p--;
      }
      break;
    }
  }

  if (size > 0) {
    output.buffer[output.length < size ? output.length : size - 1] = '\0';
  }
  return (int)output.length;
}

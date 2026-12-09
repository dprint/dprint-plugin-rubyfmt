//! The C standard library functions Prism needs that are better written in
//! Rust, for wasm32-unknown-unknown, which has no libc. The rest are in
//! `wasm-libc/libc.c`.

use std::alloc::Layout;
use std::ffi::c_char;
use std::ffi::c_int;
use std::ffi::c_void;

/// `max_align_t` on wasm32, which is what malloc guarantees.
const ALIGN: usize = 16;
/// Each allocation starts with its size, so `free` and `realloc` can rebuild
/// the layout. It takes up a whole alignment so the pointer after it stays aligned.
const HEADER_SIZE: usize = ALIGN;

const ERANGE: c_int = 34;

unsafe extern "C" {
  static mut errno: c_int;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
  unsafe { allocate(size, false) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut c_void {
  match count.checked_mul(size) {
    Some(size) => unsafe { allocate(size, true) },
    None => std::ptr::null_mut(),
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn realloc(ptr: *mut c_void, new_size: usize) -> *mut c_void {
  if ptr.is_null() {
    return unsafe { malloc(new_size) };
  }
  let Some(new_total_size) = new_size.checked_add(HEADER_SIZE) else {
    return std::ptr::null_mut();
  };
  unsafe {
    let (base, layout) = allocation_of(ptr);
    let new_base = std::alloc::realloc(base, layout, new_total_size);
    if new_base.is_null() {
      return std::ptr::null_mut();
    }
    new_base.cast::<usize>().write(new_total_size);
    new_base.add(HEADER_SIZE).cast()
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(ptr: *mut c_void) {
  if ptr.is_null() {
    return;
  }
  unsafe {
    let (base, layout) = allocation_of(ptr);
    std::alloc::dealloc(base, layout);
  }
}

/// Prism only calls this on the text of a float literal it has already
/// validated (decimal, with the underscores removed), so it doesn't handle
/// hexadecimal floats, infinity or NaN.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn strtod(s: *const c_char, end: *mut *mut c_char) -> f64 {
  let bytes = unsafe { std::ffi::CStr::from_ptr(s) }.to_bytes();
  let start = bytes.iter().take_while(|b| b.is_ascii_whitespace()).count();
  let length = float_prefix_len(&bytes[start..]);
  let value = if length == 0 {
    0.0
  } else {
    // the prefix is ASCII, and Rust parses every decimal float C does
    let text = unsafe { std::str::from_utf8_unchecked(&bytes[start..start + length]) };
    text.parse::<f64>().unwrap_or(0.0)
  };

  if !end.is_null() {
    let end_offset = if length == 0 { 0 } else { start + length };
    unsafe { *end = s.add(end_offset).cast_mut() };
  }
  if value.is_infinite() || (value == 0.0 && has_nonzero_digit(&bytes[start..start + length])) {
    unsafe { errno = ERANGE };
  }
  value
}

unsafe fn allocate(size: usize, zeroed: bool) -> *mut c_void {
  let Some(total_size) = size.checked_add(HEADER_SIZE) else {
    return std::ptr::null_mut();
  };
  let Ok(layout) = Layout::from_size_align(total_size, ALIGN) else {
    return std::ptr::null_mut();
  };
  unsafe {
    let base = if zeroed {
      std::alloc::alloc_zeroed(layout)
    } else {
      std::alloc::alloc(layout)
    };
    if base.is_null() {
      return std::ptr::null_mut();
    }
    base.cast::<usize>().write(total_size);
    base.add(HEADER_SIZE).cast()
  }
}

unsafe fn allocation_of(ptr: *mut c_void) -> (*mut u8, Layout) {
  unsafe {
    let base = ptr.cast::<u8>().sub(HEADER_SIZE);
    let total_size = base.cast::<usize>().read();
    (base, Layout::from_size_align_unchecked(total_size, ALIGN))
  }
}

/// The length of the longest prefix that's a decimal float, like
/// `-12.5e+3`, or 0 when there isn't one.
fn float_prefix_len(bytes: &[u8]) -> usize {
  let digits_from = |index: usize| {
    bytes[index.min(bytes.len())..]
      .iter()
      .take_while(|b| b.is_ascii_digit())
      .count()
  };

  let mut index = 0;
  if matches!(bytes.first(), Some(b'+' | b'-')) {
    index += 1;
  }
  let integer_digits = digits_from(index);
  index += integer_digits;
  let mut fraction_digits = 0;
  if bytes.get(index) == Some(&b'.') {
    fraction_digits = digits_from(index + 1);
    if integer_digits > 0 || fraction_digits > 0 {
      index += 1 + fraction_digits;
    }
  }
  if integer_digits == 0 && fraction_digits == 0 {
    return 0;
  }

  if matches!(bytes.get(index), Some(b'e' | b'E')) {
    let mut exponent_index = index + 1;
    if matches!(bytes.get(exponent_index), Some(b'+' | b'-')) {
      exponent_index += 1;
    }
    let exponent_digits = digits_from(exponent_index);
    if exponent_digits > 0 {
      index = exponent_index + exponent_digits;
    }
  }
  index
}

fn has_nonzero_digit(bytes: &[u8]) -> bool {
  let mantissa_end = bytes
    .iter()
    .position(|b| matches!(b, b'e' | b'E'))
    .unwrap_or(bytes.len());
  bytes[..mantissa_end].iter().any(|b| matches!(b, b'1'..=b'9'))
}

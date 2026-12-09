use std::path::Path;

use dprint_core::configuration::resolve_new_line_kind;
use rubyfmt::RichFormatError;

use crate::configuration::Configuration;

/// Error that occurred while formatting Ruby text.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
  /// The text is not valid Ruby.
  #[error("{0}")]
  Syntax(String),
  /// rubyfmt failed to write its output.
  #[error(transparent)]
  Io(std::io::Error),
  /// rubyfmt's output wasn't UTF-8.
  #[error(transparent)]
  InvalidUtf8(#[from] std::string::FromUtf8Error),
}

pub fn format_text(_file_path: &Path, input_text: &str, config: &Configuration) -> Result<Option<String>, FormatError> {
  // rubyfmt writes its own newlines as line feeds but keeps any carriage returns
  // inside strings, so give it line feeds only and apply the newline kind afterwards
  let new_line = resolve_new_line_kind(input_text, config.new_line_kind);
  let input = if input_text.contains('\r') {
    input_text.replace("\r\n", "\n").into()
  } else {
    std::borrow::Cow::Borrowed(input_text)
  };
  let formatted = match rubyfmt::format_buffer(input.as_bytes()) {
    Ok(formatted) => String::from_utf8(formatted)?,
    Err(RichFormatError::SyntaxError) => return Err(FormatError::Syntax(syntax_error_message(&input))),
    Err(RichFormatError::IOError(err)) => return Err(FormatError::Io(err)),
  };

  let formatted = if new_line == "\n" {
    formatted
  } else {
    formatted.replace('\n', new_line)
  };
  if formatted == input_text {
    Ok(None)
  } else {
    Ok(Some(formatted))
  }
}

/// rubyfmt only says there was a syntax error, so parse the text again the way
/// it does to find the first error and where it is.
fn syntax_error_message(text: &str) -> String {
  use ruby_prism_sys::*;

  // ruby_prism's `Diagnostic::message` panics on a message that isn't UTF-8,
  // which happens when Prism quotes an invalid escape sequence back, so this
  // reads the diagnostics directly
  let first_error = unsafe {
    let mut parser = std::mem::MaybeUninit::<pm_parser_t>::uninit();
    pm_parser_init(parser.as_mut_ptr(), text.as_ptr(), text.len(), std::ptr::null());
    let node = pm_parse(parser.as_mut_ptr());
    let diagnostic = parser.assume_init_ref().error_list.head.cast::<pm_diagnostic_t>();
    let first_error = diagnostic.as_ref().map(|diagnostic| {
      let offset = (diagnostic.location.start as usize).saturating_sub(text.as_ptr() as usize);
      let message = std::ffi::CStr::from_ptr(diagnostic.message)
        .to_string_lossy()
        .into_owned();
      (offset.min(text.len()), message)
    });
    pm_node_destroy(parser.as_mut_ptr(), node);
    pm_parser_free(parser.as_mut_ptr());
    first_error
  };

  match first_error {
    Some((offset, message)) => {
      let (line, column) = line_and_column(text, offset);
      format!("Syntax error ({line}:{column}): {message}")
    }
    None => "Syntax error".to_string(),
  }
}

/// One based line and column, where the column counts characters.
fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
  let offset = (0..=offset)
    .rev()
    .find(|offset| text.is_char_boundary(*offset))
    .unwrap_or(0);
  let before = &text[..offset];
  let line_start = before.rfind('\n').map(|index| index + 1).unwrap_or(0);
  let line = before.matches('\n').count() + 1;
  let column = before[line_start..].chars().count() + 1;
  (line, column)
}

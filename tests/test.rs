extern crate dprint_development;
extern crate dprint_plugin_rubyfmt;

use std::path::PathBuf;
use std::sync::Arc;

use dprint_core::configuration::*;
use dprint_development::*;
use dprint_plugin_rubyfmt::configuration::Configuration;
use dprint_plugin_rubyfmt::configuration::resolve_config;
use dprint_plugin_rubyfmt::*;

#[test]
fn test_specs() {
  let global_config = GlobalConfiguration::default();

  run_specs(
    &PathBuf::from("./tests/specs"),
    &ParseSpecOptions {
      default_file_name: "file.rb",
    },
    &RunSpecsOptions {
      fix_failures: false,
      format_twice: true,
    },
    {
      let global_config = global_config.clone();
      Arc::new(move |file_path, file_text, _range, spec_config| {
        let spec_config: ConfigKeyMap = serde_json::from_value(spec_config.clone().into()).unwrap();
        let config_result = resolve_config(spec_config, &global_config);
        ensure_no_diagnostics(&config_result.diagnostics);

        format_text(file_path, file_text, &config_result.config).map_err(|err| err.into())
      })
    },
    Arc::new(move |_file_path, _file_text, _spec_config| panic!("Plugin does not support dprint-core tracing.")),
  )
}

#[test]
fn should_fail_on_syntax_error() {
  let err = format("def foo(\n  1\n", &default_config()).unwrap_err();
  assert_eq!(
    err.to_string(),
    "Syntax error (2:3): unexpected integer; expected a `)` to close the parameters"
  );
}

#[test]
fn should_count_characters_for_the_error_column() {
  let err = format("x = \"é\" + )\n", &default_config()).unwrap_err();
  assert!(err.to_string().starts_with("Syntax error (1:11): "), "{err}");
}

#[test]
fn should_use_lf_for_crlf_input() {
  let result = format("def foo\r\n1\r\nend\r\n", &default_config()).unwrap();
  assert_eq!(result.unwrap(), "def foo\n  1\nend\n");
}

#[test]
fn should_keep_crlf_with_auto() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::Auto;
  let result = format("def foo\r\nx = <<~EOS\r\n  a\r\nEOS\r\nend\r\n", &config).unwrap();
  assert_eq!(result.unwrap(), "def foo\r\n  x = <<~EOS\r\n    a\r\n  EOS\r\nend\r\n");
}

#[test]
fn should_return_none_for_formatted_crlf_text() {
  let mut config = default_config();
  config.new_line_kind = NewLineKind::CarriageReturnLineFeed;
  let result = format("def foo\r\n  1\r\nend\r\n", &config).unwrap();
  assert!(result.is_none());
}

#[test]
fn should_report_unknown_property() {
  let mut config = ConfigKeyMap::new();
  config.insert("lineWidth".to_string(), ConfigKeyValue::Number(80));
  let result = resolve_config(config, &GlobalConfiguration::default());
  let property_names = result
    .diagnostics
    .iter()
    .map(|d| d.property_name.as_str())
    .collect::<Vec<_>>();
  assert_eq!(property_names, ["lineWidth"]);
}

#[test]
fn should_have_schema_defaults_matching_resolved_config() {
  let schema: serde_json::Value = serde_json::from_str(include_str!("../deployment/schema.json")).unwrap();
  let properties = schema["properties"].as_object().unwrap();
  let config = serde_json::to_value(default_config()).unwrap();
  let config = config.as_object().unwrap();
  assert_eq!(properties.len(), config.len());
  for (key, value) in config {
    assert_eq!(&properties[key]["default"], value, "default of {key}");
  }
}

fn format(text: &str, config: &Configuration) -> Result<Option<String>, FormatError> {
  format_text(&PathBuf::from("./file.rb"), text, config)
}

fn default_config() -> Configuration {
  resolve_config(Default::default(), &GlobalConfiguration::default()).config
}

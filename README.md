# dprint-plugin-rubyfmt

[![npm version](https://img.shields.io/npm/v/@dprint/rubyfmt.svg)](https://www.npmjs.com/package/@dprint/rubyfmt) [![CI](https://github.com/dprint/dprint-plugin-rubyfmt/workflows/CI/badge.svg)](https://github.com/dprint/dprint-plugin-rubyfmt/actions?query=workflow%3ACI)

Adapter for [rubyfmt](https://github.com/fables-tales/rubyfmt) for use as a formatting plugin in [dprint](https://github.com/dprint/dprint). It formats [Ruby](https://www.ruby-lang.org) files (`.rb`, `.rbi`, `.rake`, `.gemspec`, `.ru`, `Gemfile` and `Rakefile`).

## Install

[Install](https://dprint.dev/install/) and [setup](https://dprint.dev/setup/) dprint.

Then in your project's directory with a dprint.json file, run:

```shellsession
dprint add rubyfmt
```

Note: You do not need rubyfmt or Ruby installed globally as dprint will run rubyfmt from the .wasm file in a sandboxed environment.

## Configuration

rubyfmt has no options: it always indents with two spaces and wraps at 120 columns. So the global `lineWidth`, `indentWidth` and `useTabs` in your dprint.json don't apply to it. The only option is `newLineKind`:

```jsonc
{
  "rubyfmt": {
    "newLineKind": "crlf",
  },
  "plugins": [
    // ...etc...
  ],
}
```

It defaults to the global `newLineKind`, or `"lf"`.

The rubyfmt CLI's `--header-opt-in` and `--header-opt-out` aren't supported. Use dprint's `excludes` instead. Range formatting isn't supported.

For an overview of the config, see https://dprint.dev/plugins/rubyfmt/config/

## JS Formatting API

- [JS Formatter](https://github.com/dprint/js-formatter) - Browser/Deno and Node
- [npm package](https://www.npmjs.com/package/@dprint/rubyfmt)

## Versioning

This repo automatically upgrades to the latest release of rubyfmt once a day. rubyfmt publishes every change to its main branch as a prerelease, and this only follows its releases. You can check which version of rubyfmt is being used by looking at the `rubyfmt` entry in the Cargo.toml file in this repo:

https://github.com/dprint/dprint-plugin-rubyfmt/blob/main/Cargo.toml

At the moment, the version of this plugin does not reflect the version of rubyfmt.

## Building

rubyfmt parses with [Prism](https://github.com/ruby/prism), which is C, so building the Wasm file needs a `clang` that can target `wasm32-unknown-unknown`. That target has no C standard library, so [wasm-libc](wasm-libc) has the small part of one that Prism uses.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details. rubyfmt and Prism are also MIT licensed.

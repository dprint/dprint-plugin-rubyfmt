# @dprint/rubyfmt

npm distribution of [dprint-plugin-rubyfmt](https://github.com/dprint/dprint-plugin-rubyfmt) which is an adapter plugin for [rubyfmt](https://github.com/fables-tales/rubyfmt).

Use this with [@dprint/formatter](https://github.com/dprint/js-formatter) or just use @dprint/formatter and download the [dprint-plugin-rubyfmt Wasm file](https://github.com/dprint/dprint-plugin-rubyfmt/releases).

## Example

```ts
import { createFromBuffer } from "@dprint/formatter";
import { getBuffer } from "@dprint/rubyfmt";

const formatter = createFromBuffer(getBuffer());

console.log(formatter.formatText({
  filePath: "file.rb",
  fileText: "def foo(a,b) = a+b",
}));
```

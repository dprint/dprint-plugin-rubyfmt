// @ts-check
const assert = require("assert");
const createFromBuffer = require("@dprint/formatter").createFromBuffer;
const getBuffer = require("./index").getBuffer;

const formatter = createFromBuffer(getBuffer());
const result = formatter.formatText({
  filePath: "file.rb",
  fileText: "class Foo\ndef bar(a,b) = {a=>1.5e3, \"b\"=>b}\nend\n",
});

assert.strictEqual(result, "class Foo\n  def bar(a, b) = {a => 1.5e3, \"b\" => b}\nend\n");

// a syntax error is reported with its position rather than trapping
assert.throws(
  () => formatter.formatText({ filePath: "file.rb", fileText: "def foo(\n" }),
  /Syntax error \(1:9\)/,
);

// deeply nested code needs the larger stack
const depth = 500;
const nested = "[".repeat(depth) + "]".repeat(depth) + "\n";
assert.ok(formatter.formatText({ filePath: "file.rb", fileText: nested }).startsWith("[\n"));

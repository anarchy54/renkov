"use strict";

const { test, before } = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { Renkov, difference } = require("../src/renkov");

/** @type {import("../src/renkov").Renkov} */
let renkov;

before(async () => {
  renkov = await Renkov.load(readFileSync(join(__dirname, "../renkov.wasm")));
});

test("formats and passes options on", () => {
  assert.equal(renkov.format("select a,b from t", {}).text, "SELECT\n    a,\n    b\nFROM\n    t;");
  assert.equal(
    renkov.format("SELECT a,b FROM t", { "keyword-case": "lower", "indent-width": 2, "comma-style": "leading" }).text,
    "select\n  a\n  , b\nfrom\n  t;",
  );
});

test("reports problems with offsets in the formatted text", () => {
  const { text, problems } = renkov.format("select '한글😀';select 1 from;", {});
  assert.equal(text, "SELECT\n    '한글😀';\n\nselect 1 from;");
  assert.equal(problems.length, 1);
  assert.equal(problems[0].start, text.lastIndexOf(";"));
  assert.match(problems[0].message, /unexpected ';'/);
});

test("formats only statements in the range", () => {
  const sql = "select '한' ;\nselect  2;\nselect  3;";
  const start = sql.indexOf("2");
  assert.equal(renkov.format(sql, {}, { start, end: start + 1 }).text, "select '한' ;\nSELECT\n    2;\nselect  3;");
});

test("survives large and deeply nested input", () => {
  const large = "select a, b from t where x = 1 and y = 2;\n".repeat(100000);
  assert.equal(renkov.format(large, {}).problems.length, 0);
  assert.equal(renkov.format(`select ${"(".repeat(290)}1${")".repeat(290)}`, {}).problems.length, 1);
  assert.equal(renkov.format(`select ${"(".repeat(140)}1${")".repeat(140)}`, {}).problems.length, 0);
  assert.equal(renkov.format("select 1", {}).text, "SELECT\n    1;");
});

test("difference finds the smallest edit", () => {
  const apply = (a, b) => {
    const e = difference(a, b);
    assert.equal(a.slice(0, e.start) + e.text + a.slice(e.end), b);
    return e;
  };
  assert.deepEqual(apply("abcdef", "abXdef"), { start: 2, end: 3, text: "X" });
  apply("", "abc");
  apply("aaa", "aa");
  apply("a\r\nb", "a\r\n\r\nb");
  apply("😀", "😁");
  apply("x  😀", "x 😀");
});

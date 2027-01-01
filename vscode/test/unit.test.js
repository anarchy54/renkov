"use strict";

const { test, before } = require("node:test");
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const { createHash } = require("node:crypto");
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

test("settings have the same defaults everywhere", () => {
  const read = (path) => readFileSync(join(__dirname, "../..", path), "utf8");
  const extension = read("vscode/src/extension.js");
  const dbeaver = read("dbeaver/src/main/java/renkov/Setting.java");
  const readme = read("README.md");
  const texts = ["package.nls.json", "package.nls.ko.json"].map((f) => JSON.parse(read(`vscode/${f}`)));
  const long = Array(6).fill("a_long_name = 'value'").join(" and ");
  const sql = `select from; with a as (select (select 1) x, count(*), case when a then 1 end, a_long_name(${"abcdefghi, ".repeat(5)}12),
    f(a) as ${"long".repeat(18)} from t join u on a = b where a = 1 and b in (${"1, ".repeat(40)}1) group by 1 having a and b)
    , b as (select case when ${long} then 1 when a or b and c then 2 end, case when (${long}) then 1 end, ${"a_long_name + ".repeat(9)}1 from t where a != 1 and (${long}))
    select 1; values (1), (2); create table t (a int) with (a = 1); update t set a = 1 where a;
    select a from t pivot (sum(a) for b in (1)); create function f() returns int return 1; create function f() returns int return f(${long});
    merge into t using u on a = b when matched then delete`;
  const options = {};
  let n = 0;
  for (const { title, properties } of JSON.parse(read("vscode/package.json")).contributes.configuration) {
    for (const [key, { default: value }] of Object.entries(properties)) {
      const name = key.replace("renkov.", "");
      texts.forEach((t) => assert.ok(t[name] && t[title.slice(1, -1)], key));
      assert.ok(readme.includes(`\`${name}\``), key);
      if (name === "showProblems") continue;
      const option = name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
      assert.ok(extension.includes(`"${option}": config.get("${name}", ${JSON.stringify(value)}),`), key);
      assert.ok(readme.includes(`\`${option}\``), key);
      const standard = option === "add-semicolon" ? false : value;
      const java = dbeaver.match(new RegExp(`"${option}", (?:CASES, |List.*?\\), )?"?(\\w+)"?,`));
      assert.equal(java?.[1], String(standard), key);
      options[option] = value;
      n++;
    }
  }
  assert.equal(dbeaver.match(/^ +(flag|number|choice)\("/gm).length, n);
  assert.equal(renkov.format(sql, options).text, renkov.format(sql, {}).text);
  // The core knows the names: every one of them has an effect.
  for (const [option, value] of Object.entries(options)) {
    if (typeof value === "boolean") {
      assert.notEqual(renkov.format(sql, { [option]: !value }).text, renkov.format(sql, {}).text, option);
    }
  }
});

test("the extension is a single file, as VS Code for the Web needs it", () => {
  const module = { exports: {} };
  const load = new Function("module", "exports", "require", readFileSync(join(__dirname, "../dist/extension.js"), "utf8"));
  load(module, module.exports, (name) => {
    assert.equal(name, "vscode");
    return {};
  });
  assert.equal(typeof module.exports.activate, "function");
});

test("the web page is a single file that cannot send anything", () => {
  execFileSync(process.execPath, [join(__dirname, "../../web/build.js")]);
  const html = readFileSync(join(__dirname, "../../web/dist/renkov.html"), "utf8");
  const policy = html.match(/Content-Security-Policy" content="(.*?)"/)[1];
  assert.match(policy, /default-src 'none'/);
  assert.doesNotMatch(policy, /https?:|connect-src|\*/);
  const script = html.match(/<script>([^]*)<\/script>/)[1];
  assert.ok(policy.includes(createHash("sha256").update(script).digest("base64")));
  assert.doesNotMatch(html.replace(script, ""), /<(script|link|img|iframe)[^>]+(src|href)="(?!data:)/);
  const groups = JSON.parse(script.match(/^const GROUPS = (.*);$/m)[1]);
  const { configuration } = JSON.parse(readFileSync(join(__dirname, "../package.json"), "utf8")).contributes;
  const names = configuration.flatMap((c) => Object.keys(c.properties)).filter((n) => n !== "renkov.showProblems");
  assert.deepEqual(groups.flatMap((g) => g.options.map((o) => `renkov.${o.name}`)), names);
});

test("all parts have the same version", () => {
  const read = (path) => readFileSync(join(__dirname, "../..", path), "utf8");
  const { version } = JSON.parse(read("vscode/package.json"));
  assert.equal(JSON.parse(read("vscode/package-lock.json")).version, version);
  assert.equal(read("Cargo.toml").match(/^version = "(.*)"/m)?.[1], version);
  assert.equal(read("dbeaver/pom.xml").match(/<version>(.*?)<\/version>/)?.[1], version);
  assert.match(read("CHANGELOG.md"), new RegExp(`^## ${version} `, "m"));
});

test("reports problems with offsets in the formatted text", () => {
  const { text, problems } = renkov.format("select '한글😀';select 1 from;", {});
  assert.equal(
    text,
    "SELECT\n    '한글😀';\n\n-- [renkov error] 5:14 unexpected ';', expected name\nselect 1 from;",
  );
  assert.equal(problems.length, 1);
  assert.equal(problems[0].start, text.lastIndexOf(";"));
  assert.match(problems[0].message, /unexpected ';'$|expected name$/);
  assert.equal(problems[0].original, "select '한글😀';select 1 from".length);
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

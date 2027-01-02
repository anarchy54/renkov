// Puts the formatter, its settings and the page into one file: web/dist/renkov.html.
// Needs vscode/renkov.wasm, see vscode/build-wasm.js.
"use strict";

const { createHash } = require("node:crypto");
const { mkdirSync, readFileSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const { gzipSync } = require("node:zlib");

const root = join(__dirname, "..");
const read = (/** @type {string} */ path) => readFileSync(join(root, path), "utf8");
const base64 = (/** @type {Buffer} */ bytes) => bytes.toString("base64");
/**
 * A picture of brand/ as an address, because the page has to be one file. PNG, not SVG: with an
 * SVG in the page, Chromium on Linux makes lines with bold words higher than their line numbers.
 */
const picture = (/** @type {string} */ name) => `data:image/png;base64,${base64(readFileSync(join(root, "brand", name)))}`;

/** The settings of the VS Code extension, with the short names DBeaver shows. */
function settings() {
  const { contributes } = JSON.parse(read("vscode/package.json"));
  const texts = JSON.parse(read("vscode/package.nls.ko.json"));
  const labels = Object.fromEntries(
    [...read("dbeaver/src/main/java/renkov/Setting.java").matchAll(/^ +(?:flag|number|choice)\("([\w-]+)", .*, "(.*?)"\)/gm)].map(
      (m) => [m[1], m[2]],
    ),
  );
  // DBeaver passes single queries, so its text has a warning that does not apply here.
  labels["add-semicolon"] = "빠진 ; 넣기";
  const groups = [];
  for (const { title, properties } of contributes.configuration) {
    const options = [];
    for (const [key, p] of Object.entries(properties)) {
      const name = key.replace("renkov.", "");
      if (name === "showProblems") continue; // only about VS Code's editor
      const id = name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
      if (!labels[id] || !texts[name]) throw new Error(`no text for ${name}`);
      options.push({ id, name, label: labels[id], text: texts[name], standard: p.default, values: p.enum, min: p.minimum, max: p.maximum });
    }
    if (options.length) groups.push({ title: texts[title.slice(1, -1)], options });
  }
  return groups;
}

const script = [
  '"use strict";',
  `const { Renkov } = (() => { const module = { exports: {} };\n${read("vscode/src/renkov.js")}\nreturn module.exports; })();`,
  `const GROUPS = ${JSON.stringify(settings())};`,
  `const WASM = "${base64(gzipSync(readFileSync(join(root, "vscode/renkov.wasm")), { level: 9 }))}";`,
  read("web/app.js"),
].join("\n");
if (/<\/script|<!--/i.test(script)) throw new Error("the script would end early");

// Only in the source of the page, because the licenses have to go with every copy.
const licenses = `${read("LICENSE")}\n${read("THIRD-PARTY-NOTICES.txt")}`.trim();
if (/--!?>/.test(licenses)) throw new Error("the comment would end early");

const parts = {
  scriptHash: `'sha256-${createHash("sha256").update(script).digest("base64")}'`,
  style: read("web/style.css"),
  logo: picture("logo-horizontal-dark-120.png"), // the header is dark in both themes
  favicon: picture("symbol-light-96.png"),
  darkFavicon: picture("symbol-dark-96.png"),
  version: JSON.parse(read("vscode/package.json")).version,
  licenses,
  script,
};
const html = read("web/index.html").replace(/\{\{(\w+)\}\}/g, (_, name) => parts[/** @type {keyof typeof parts} */ (name)]);
mkdirSync(join(__dirname, "dist"), { recursive: true });
writeFileSync(join(__dirname, "dist/renkov.html"), html);
console.log(`web/dist/renkov.html: ${Math.round(Buffer.byteLength(html) / 1024)} KB`);

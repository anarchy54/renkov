// Compiles the formatter to renkov.wasm.
"use strict";

const { execFileSync } = require("node:child_process");
const { copyFileSync, statSync } = require("node:fs");
const { join } = require("node:path");

const root = join(__dirname, "..");
execFileSync("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", "-p", "renkov-wasm"], {
  cwd: root,
  stdio: "inherit",
});
const target = join(__dirname, "renkov.wasm");
copyFileSync(join(root, "target/wasm32-unknown-unknown/release/renkov_wasm.wasm"), target);
console.log(`renkov.wasm: ${Math.round(statSync(target).size / 1024)} KB`);

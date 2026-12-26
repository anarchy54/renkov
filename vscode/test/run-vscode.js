// Runs suite.js inside a real VS Code.
"use strict";

const { join } = require("node:path");
const { mkdtempSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { runTests } = require("@vscode/test-electron");

const workspace = mkdtempSync(join(tmpdir(), "renkov-"));
runTests({
  extensionDevelopmentPath: join(__dirname, ".."),
  extensionTestsPath: join(__dirname, "suite.js"),
  launchArgs: [workspace, "--disable-extensions"],
}).catch((e) => {
  console.error(e);
  process.exit(1);
});

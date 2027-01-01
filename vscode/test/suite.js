"use strict";

const assert = require("node:assert/strict");
const vscode = require("vscode");

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function open(name, text) {
  const uri = vscode.Uri.joinPath(vscode.workspace.workspaceFolders[0].uri, name);
  await vscode.workspace.fs.writeFile(uri, Buffer.from(text));
  const document = await vscode.workspace.openTextDocument(uri);
  await vscode.window.showTextDocument(document);
  return document;
}

async function type(document, text) {
  const edit = new vscode.WorkspaceEdit();
  edit.insert(document.uri, new vscode.Position(0, 0), text);
  await vscode.workspace.applyEdit(edit);
}

exports.run = async () => {
  // Saving formats without any settings.
  const document = await open("a.sql", "select a,b from t where x=1 and y=2;\n");
  assert.equal(document.languageId, "sql");
  await vscode.extensions.getExtension("anarchy54.renkov").activate();
  const editor = vscode.workspace.getConfiguration("editor", document);
  assert.equal(editor.get("formatOnSave"), true);
  assert.equal(editor.get("defaultFormatter"), "anarchy54.renkov");
  const [edit] = await vscode.commands.executeCommand("vscode.executeFormatDocumentProvider", document.uri, {});
  assert.ok(edit);

  // VS Code itself runs nothing on save, no matter which formatter is installed, until
  // its window is completely up. That can take a few seconds on a busy machine.
  const formatted = "SELECT\n    a,\n    b\nFROM\n    t\nWHERE\n    x = 1\n    AND y = 2;\n";
  const start = Date.now();
  do {
    assert.ok(Date.now() - start < 30000, "saving does not format");
    await type(document, " ");
    await document.save();
  } while (document.getText() !== formatted);
  console.log(`formatted on save after ${Date.now() - start} ms`);
  // From then on every save has to work.
  for (let i = 0; i < 30; i++) {
    await type(document, " ");
    await document.save();
    assert.equal(document.getText(), formatted, `save ${i}`);
  }
  assert.equal(document.isDirty, false);

  // Broken statements are kept and marked.
  const broken = await open("b.sql", "select  1;\nselect a from ;\n");
  await type(broken, " ");
  await broken.save();
  const comment = "-- [renkov error] 5:15 unexpected ';', expected name\n";
  assert.equal(broken.getText(), `SELECT\n    1;\n\n${comment}select a from ;\n`);
  await sleep(200);
  const [diagnostic] = vscode.languages.getDiagnostics(broken.uri);
  assert.equal(diagnostic.source, "renkov");
  assert.equal(diagnostic.range.start.line, 4);

  await vscode.workspace.getConfiguration("renkov").update("keywordCase", "lower", vscode.ConfigurationTarget.Workspace);
  await type(document, " ");
  await document.save();
  assert.ok(document.getText().startsWith("select\n"));
  await vscode.workspace.getConfiguration("renkov").update("breakFrom", false, vscode.ConfigurationTarget.Workspace);
  await type(document, " ");
  await document.save();
  assert.ok(document.getText().includes("\nfrom t\n"));

  const range = await open("c.sql", "select  1;\nselect  2;\n");
  const edits = await vscode.commands.executeCommand(
    "vscode.executeFormatRangeProvider",
    range.uri,
    new vscode.Range(1, 0, 1, 10),
    { tabSize: 4, insertSpaces: true },
  );
  assert.equal(edits.length, 1);
  assert.equal(edits[0].range.start.line, 1);
  console.log("VS Code suite passed");
};

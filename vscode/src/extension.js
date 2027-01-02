// @ts-check
"use strict";

const vscode = require("vscode");
const { Renkov, difference } = require("./renkov");

/** @param {vscode.ExtensionContext} context */
function activate(context) {
  /** @type {Promise<Renkov> | undefined} */
  let loading;
  const load = () =>
    (loading ??= Promise.resolve(
      vscode.workspace.fs.readFile(vscode.Uri.joinPath(context.extensionUri, "renkov.wasm")),
    ).then((bytes) => Renkov.load(bytes)));

  const diagnostics = vscode.languages.createDiagnosticCollection("renkov");

  /**
   * @param {vscode.TextDocument} document
   * @param {vscode.CancellationToken} token
   * @param {vscode.Range} [range]
   */
  async function format(document, token, range) {
    const renkov = await load();
    if (token.isCancellationRequested) {
      return [];
    }
    const config = vscode.workspace.getConfiguration("renkov", document);
    const text = document.getText();
    const result = renkov.format(
      text,
      {
        "line-width": config.get("lineWidth", 80),
        "indent-width": config.get("indentWidth", 4),
        "use-tabs": config.get("useTabs", false),
        "comma-style": config.get("commaStyle", "trailing"),
        "keyword-case": config.get("keywordCase", "upper"),
        "type-case": config.get("typeCase", "upper"),
        "function-case": config.get("functionCase", "lower"),
        "full-type-names": config.get("fullTypeNames", true),
        "add-as": config.get("addAs", true),
        "standard-operators": config.get("standardOperators", true),
        "add-semicolon": config.get("addSemicolon", true),
        "add-error-comments": config.get("addErrorComments", true),
        "break-with": config.get("breakWith", true),
        "break-select": config.get("breakSelect", true),
        "break-from": config.get("breakFrom", true),
        "break-on": config.get("breakOn", false),
        "on-style": config.get("onStyle", "trailing"),
        "break-where": config.get("breakWhere", true),
        "break-conditions": config.get("breakConditions", true),
        "break-group-by": config.get("breakGroupBy", false),
        "break-subqueries": config.get("breakSubqueries", true),
        "break-values": config.get("breakValues", true),
        "break-case": config.get("breakCase", true),
        "break-when": config.get("breakWhen", true),
        "break-then": config.get("breakThen", false),
        "break-all-then": config.get("breakAllThen", true),
        "break-closing-then": config.get("breakClosingThen", false),
        "then-style": config.get("thenStyle", "indented"),
        "break-parentheses": config.get("breakParentheses", true),
        "break-lists": config.get("breakLists", true),
        "break-arguments": config.get("breakArguments", false),
        "break-alias": config.get("breakAlias", true),
        "break-operators": config.get("breakOperators", true),
        "break-set": config.get("breakSet", true),
        "break-columns": config.get("breakColumns", true),
        "break-properties": config.get("breakProperties", true),
        "break-table-functions": config.get("breakTableFunctions", true),
        "break-functions": config.get("breakFunctions", true),
        "break-merge": config.get("breakMerge", true),
        "break-return": config.get("breakReturn", true),
        "indent-functions": config.get("indentFunctions", true),
      },
      range && { start: document.offsetAt(range.start), end: document.offsetAt(range.end) },
    );
    if (config.get("showProblems", true) && result.problems.length > 0) {
      report(document, text, result);
    } else {
      diagnostics.delete(document.uri);
    }
    if (result.text === text) {
      return [];
    }
    const edit = difference(text, result.text);
    return [
      vscode.TextEdit.replace(
        new vscode.Range(document.positionAt(edit.start), document.positionAt(edit.end)),
        edit.text,
      ),
    ];
  }

  /**
   * @param {vscode.TextDocument} document
   * @param {string} text
   * @param {{ text: string, problems: import("./renkov").Problem[] }} result
   */
  function report(document, text, result) {
    const show = () => {
      diagnostics.set(
        document.uri,
        result.problems.map((p) => {
          const diagnostic = new vscode.Diagnostic(
            new vscode.Range(document.positionAt(p.start), document.positionAt(p.end)),
            `${vscode.env.language.startsWith("ko") ? "포맷하지 않음" : "Not formatted"}: ${p.message}`,
            vscode.DiagnosticSeverity.Warning,
          );
          diagnostic.source = "Renkov";
          return diagnostic;
        }),
      );
    };
    if (result.text === text) {
      show();
      return;
    }
    // The positions are those in the formatted text, so wait until it is there.
    const wait = vscode.workspace.onDidChangeTextDocument((e) => {
      if (e.document === document && e.contentChanges.length > 0) {
        wait.dispose();
        if (document.getText() === result.text) {
          show();
        }
      }
    });
    setTimeout(() => wait.dispose(), 5000);
  }

  context.subscriptions.push(
    diagnostics,
    vscode.languages.registerDocumentFormattingEditProvider("sql", {
      provideDocumentFormattingEdits: (document, _options, token) => format(document, token),
    }),
    vscode.languages.registerDocumentRangeFormattingEditProvider("sql", {
      provideDocumentRangeFormattingEdits: (document, range, _options, token) =>
        format(document, token, range),
    }),
    vscode.workspace.onDidChangeTextDocument((e) => {
      if (e.contentChanges.length > 0) {
        diagnostics.delete(e.document.uri);
      }
    }),
    vscode.workspace.onDidCloseTextDocument((document) => diagnostics.delete(document.uri)),
  );
  // Have it ready for the first save.
  load().catch((e) => console.error("renkov", e));
}

module.exports = { activate };

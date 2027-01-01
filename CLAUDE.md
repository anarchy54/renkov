# CLAUDE.md

Behavioral guidelines to reduce common LLM coding mistakes. Merge with project-specific instructions as needed.

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:
```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

---

**These guidelines are working if:** fewer unnecessary changes in diffs, fewer rewrites due to overcomplication, and clarifying questions come before implementation rather than after mistakes.

Source: [andrej-karpathy-skills](https://github.com/forrestchang/andrej-karpathy-skills) (MIT).

## This Project

These points win over the guidelines above where they differ.

- **Options are required, not speculative.** Every style choice in the formatted SQL is an option with the same name in VS Code (`breakOn`), DBeaver and the CLI (`break-on`), and is listed in `README.md`. `vscode/test/unit.test.js` checks that they agree. This is the exception to "no configurability that wasn't requested"; it does not apply to anything else.
- **Never change the meaning.** Formatting keeps the same tokens and comments, apart from the documented additions and replacements (`AS`, `;`, type names, `<>`). Otherwise the original text stays.
- **Few rules, no exceptions.** A new layout follows the rules in `README.md` ("줄을 나누는 규칙") rather than adding a special case. When undecided, pick what reads better.
- **Fix a bug with a failing case first.** Add it to `testdata/*.in.sql` / `*.out.sql` or a Rust test, then fix it. `UPDATE=1 cargo test` rewrites the expected files: read that diff before committing.
- **Verify with** `cargo test --workspace`; after a change in `vscode/`, `npm run package && npm test` there; after a change in the formatter, `tools/verify/random.sh` (compares with Trino's own parser).

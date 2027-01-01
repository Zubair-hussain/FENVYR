# Fixing errors: one method, then the next

[Documentation](../README.md) · How it works

`engine/src/fix.rs`

<img src="https://github.com/Zubair-hussain/FENVYR/raw/main/site/diagrams/repair.svg" alt="Diagram: a compiler or test finds the error, up to four methods suggest a change, the same tool checks it, and the change is kept or taken back" loading="lazy">

<table><tr><th>Method</th><th>What it does</th><th>Similar in spirit to</th></tr><tr><td><code>compiler</code></td><td>Applies the fix the compiler marked as safe. No model</td><td>IDE quick fixes</td></tr><tr><td><code>patch</code></td><td>Shows the model the error and a few lines around it</td><td>Small patch edits</td></tr><tr><td><code>context</code></td><td>Adds the whole function, related definitions from the index, and the offline guide</td><td>Editors that search the codebase first</td></tr><tr><td><code>loop</code></td><td>The model explains the cause, tries, reads why the try failed, and tries again, three times</td><td>Agents that work in a loop</td></tr></table>

Coding tools such as Claude Code, Codex and Cursor are known for these general ideas. Fenvyr does not contain their code or call their services: every method here is its own, and all of them use the model on your computer.

After **every** attempt the change is written to disk and checked by the same tool that found the error. It is taken back if:

- the error is still there, or a new one appears in the changed lines
- it deletes working code, or rewrites far more than needed
- it hides the problem, with `@ts-ignore`, `as any`, `#[allow]`, `todo!()` and similar

The old version is saved first, so `/undo` works even after a crash. It refuses to overwrite a file you have edited since.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)

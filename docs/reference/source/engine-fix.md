# engine/src/fix.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Fixing errors with a chain of methods. When one fails, the next one runs:    0. compiler  apply the fix the compiler itself marked as safe (no model)   1. patch     show the model only the lines around the error   2. context   add the whole function, related definitions and offline docs   3. loop      let the model try again, reading why each attempt failed  Nothing counts as fixed because a model says so. Every change is written, checked with the same tool that found the error, and taken back if the error is still there, a new one appears, or the change only hides the problem.

## Functions

- [`fix`](../source/engine-fix-fix.md) 
- [`compiler`](../source/engine-fix-compiler.md) 
- [`ask`](../source/engine-fix-ask.md) 
- [`definitions`](../source/engine-fix-definitions.md) Definitions of the names used near the error, found through the index.
- [`try_change`](../source/engine-fix-try-change.md) Writes the change, checks it, and puts the old files back unless it helped.
- [`verify`](../source/engine-fix-verify.md) 
- [`failure`](../source/engine-fix-failure.md) 
- [`locate`](../source/engine-fix-locate.md) Turns the output of a failing command into a place to start fixing.
- [`is_test`](../source/engine-fix-is-test.md) 
- [`run_command`](../source/engine-fix-run-command.md) 
- [`error_line`](../source/engine-fix-error-line.md) The line that names the error. Python puts it last, the others first.
- [`summary`](../source/engine-fix-summary.md) Command output without the runtime&#x27;s own stack frames.
- [`merge_backups`](../source/engine-fix-merge-backups.md) Makes several steps one undoable change.
- [`backups`](../source/engine-fix-backups.md) 
- [`around`](../source/engine-fix-around.md) 
- [`small`](../source/engine-fix-small.md) A few lines, or the whole function when it is short: half a function invites a small model to make up the other half.
- [`function`](../source/engine-fix-function.md) The function around the error, or a wide window if there is none.
- [`reindent`](../source/engine-fix-reindent.md) Small models often drop the indentation the whole block shares.
- [`go_imports`](../source/engine-fix-go-imports.md) Adds missing standard library imports. The model only sees part of the file, so it cannot do this itself, and Go…
- [`guard`](../source/engine-fix-guard.md) Turns down answers that make an error disappear without fixing it.
- [`hash`](../source/engine-fix-hash.md) 
- [`save`](../source/engine-fix-save.md) 
- [`restore`](../source/engine-fix-restore.md) 
- [`undo`](../source/engine-fix-undo.md) Takes back the newest fix, unless the file was edited since.
- [`diff`](../source/engine-fix-diff.md) Unified diff of one changed region, which is all a fix ever makes.
- [`setup`](../source/engine-fix-setup.md) 
- [`fixer`](../source/engine-fix-fixer.md) 

[engine/src/fix.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

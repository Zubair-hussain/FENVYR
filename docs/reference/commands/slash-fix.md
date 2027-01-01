# /fix command in Fenvyr

[Documentation](../README.md) · Commands inside Fenvyr

Fix errors, or fix until a command passes.

## What to type

```
/fix [file:line] or run CMD
```

## Example

```
/fix                  every error
/fix src/main.rs:13   one error
/undo                 take the newest fix back
```

## Example

```
/fix run node price.test.js
/fix run go test ./...
/fix run python test_calc.py
```

Start Fenvyr with `fenvyr path/to/your/project`, or `fenvyr app path/to/your/project` for the window.

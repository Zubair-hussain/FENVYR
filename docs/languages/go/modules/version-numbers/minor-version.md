# Module version numbering: Minor version

Signals backward-compatible changes to the module’s public API. This release
guarantees backward compatibility and stability.

#### Example

```
vx.4.x
```

This version changes the module's public API, but not in a way that breaks
calling code. This might include changes to a module’s own dependencies or the
addition of new functions, methods, struct fields, or types.

In other words, this version might include enhancements through new functions
that another developer might want to use. However, a developer using previous
minor versions needn’t change their code otherwise.

---
Source: The Go project, https://go.dev/doc/modules/version-numbers. Licence: BSD 3-Clause, text CC BY 4.0.

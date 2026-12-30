# go.mod file reference: godebug

Indicates the default [GODEBUG](/doc/godebug) settings to be applied to the main packages of this module.
These override any toolchain defaults, and are overridden by explicit `//go:debug` lines in main packages.

### Syntax

```go
godebug debug-key=debug-value
```

debug-key

    The name of the setting to be applied.
      A list of settings and the versions they were introduced in can be found at
      GODEBUG History.

debug-value

    The value provided to the setting.
      If not otherwise specified, `0` to disable and `1` to enable the named behavior.

### Examples

* Use the new 1.23 `asynctimerchan=0` behavior:
  ```
  godebug asynctimerchan=0
  ```
* Use the default GODEBUGs from Go 1.21, but the old `panicnil=1` behavior:
  ```
  godebug (
      default=go1.21
      panicnil=1
  )
  ```

### Notes

GODEBUG settings only apply for builds of main packages and test binaries in the current module.
They have no effect when a module is used as a dependency.

See “[Go, Backwards Compatibility, and GODEBUG](/doc/godebug)” for details on backwards compatibility.

---
Source: The Go project, https://go.dev/doc/modules/gomod-ref. Licence: BSD 3-Clause, text CC BY 4.0.

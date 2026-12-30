# go.mod file reference: toolchain

Declares a suggested Go toolchain to use with this module.
Only takes effect when the module is the main module
and the default toolchain is older than the suggested toolchain.

For more see “[Go toolchains](/doc/toolchain)” and
[`toolchain` directive](/ref/mod/#go-mod-file-toolchain) in the
Go Modules Reference.

### Syntax

```go
toolchain toolchain-name
```

toolchain-name

    The suggested Go toolchain's name. Standard toolchain names take the form
      `goV` for a Go version V, as in
      `go1.21.0` and `go1.18rc1`.
      The special value `default` disables automatic toolchain switching.

### Examples

* Suggest using Go 1.21.0 or newer:
    ```
    toolchain go1.21.0
    ```

### Notes

See “[Go toolchains](/doc/toolchain)” for details about how the `toolchain` line
affects Go toolchain selection.

---
Source: The Go project, https://go.dev/doc/modules/gomod-ref. Licence: BSD 3-Clause, text CC BY 4.0.

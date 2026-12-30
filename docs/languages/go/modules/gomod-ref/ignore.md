# go.mod file reference: ignore

Specifies directory paths within the module that the `go` command should
ignore when matching package patterns.

For more, see [`ignore` directive](/ref/mod#go-mod-file-ignore) in the
Go Modules Reference.

### Syntax

```go
ignore path
```

path

    A slash-separated path to ignore. If the path starts with `./`,
    it is interpreted relative to the module root directory. Otherwise, any
    directory with that name at any depth within the module is ignored.

### Examples

* Ignore a local directory relative to the module root

  ```
  ignore ./node_modules
  ```

* Ignore all directories named `generated` anywhere in the module

  ```
  ignore generated
  ```

* Ignore multiple paths using a block

  ```
  ignore (
      static
      content/html
      ./third_party/javascript
  )
  ```

### Notes

Use the `ignore` directive to prevent the `go` command from matching
packages in generated or non-Go directories when using
wildcard patterns like `./...`. Ignored directories and their contents
are excluded from package patterns but are still present in the module
file tree.

The `ignore` directive only applies in the main module's `go.mod` file.
It has no effect in `go.mod` files of dependencies.

---
Source: The Go project, https://go.dev/doc/modules/gomod-ref. Licence: BSD 3-Clause, text CC BY 4.0.

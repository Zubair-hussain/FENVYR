# Coverage profiling support for integration tests: Working with coverage data files

Go 1.20 introduces a new tool, '`covdata`', that can be used to read and manipulate coverage data files from a `GOCOVERDIR` directory.

Go's `covdata` tool runs in a variety of modes. The general form of a `covdata` tool invocation takes the form

```
$ go tool covdata <mode> -i=<dir1,dir2,...> ...flags...
```

where the "`-i`" flag provides a list of directories to read, where each directories is derived from an execution of a coverage-instrumented binary (via `GOCOVERDIR`).

---
Source: The Go project, https://go.dev/doc/build-cover. Licence: BSD 3-Clause, text CC BY 4.0.

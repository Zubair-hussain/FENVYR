# Introduction to Go 1.25: Tools

### Go command

The `go build` `-asan` option now defaults to doing leak detection at
program exit.
This will report an error if memory allocated by C is not freed and is
not referenced by any other memory allocated by either C or Go.
These new error reports may be disabled by setting
`ASAN_OPTIONS=detect_leaks=0` in the environment when running the
program.

The Go distribution will include fewer prebuilt tool binaries. Core
toolchain binaries such as the compiler and linker will still be
included, but tools not invoked by build or test operations will be built
and run by `go tool` as needed.

The new `go.mod` `ignore` [directive](/ref/mod#go-mod-file-ignore) can be used to
specify directories the `go` command should ignore. Files in these directories
and their subdirectories  will be ignored by the `go` command when matching package
patterns, such as `all` or `./...`, but will still be included in module zip files.

The new `go doc` `-http` option will start a documentation server showing
documentation for the requested object, and open the documentation in a browser
window.

The new `go version -m -json` option will print the JSON encodings of the
`runtime/debug.BuildInfo` structures embedded in the given Go binary files.

The `go` command now supports using a subdirectory of a repository as the
path for a module root, when [resolving a module path](/ref/mod#vcs-find) using the syntax
`` to indicate
that the `root-path` corresponds to the `subdir` of the `repo-url` with
version control system `vcs`.

The new `work` package pattern matches all packages in the work (formerly called main)
modules: either the single work module in module mode or the set of workspace modules
in workspace mode.

When the go command updates the `go` line in a `go.mod` or `go.work` file,
it [no longer](/ref/mod#go-mod-file-toolchain) adds a toolchain line
specifying the command's current version.

### Vet

The `go vet` command includes new analyzers:

- [waitgroup](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/waitgroup),
  which reports misplaced calls to [`sync.WaitGroup.Add`](/pkg/sync#WaitGroup.Add); and

- [hostport](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/hostport),
  which reports uses of `fmt.Sprintf("%s:%d", host, port)` to
  construct addresses for [`net.Dial`](/pkg/net#Dial), as these will not work with
  IPv6; instead it suggests using [`net.JoinHostPort`](/pkg/net#JoinHostPort).

---
Source: The Go project, https://go.dev/doc/go1.25. Licence: BSD 3-Clause, text CC BY 4.0.

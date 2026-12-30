# Introduction to Go 1.22: Tools

### Go command

Commands in [workspaces](/ref/mod#workspaces) can now
use a `vendor` directory containing the dependencies of the
workspace. The directory is created by
[`go` `work` `vendor`](/pkg/cmd/go#hdr-Make_vendored_copy_of_dependencies),
and used by build commands when the `-mod` flag is set to
`vendor`, which is the default when a workspace `vendor`
directory is present.

Note that the `vendor` directory's contents for a workspace are different
from those of a single module: if the directory at the root of a workspace also
contains one of the modules in the workspace, its `vendor` directory
can contain the dependencies of either the workspace or of the module,
but not both.

`go` `get` is no longer supported outside of a module in the
legacy `GOPATH` mode (that is, with `GO111MODULE=off`).
Other build commands, such as `go` `build` and
`go` `test`, will continue to work indefinitely
for legacy `GOPATH` programs.

`go` `mod` `init` no longer attempts to import
module requirements from configuration files for other vendoring tools
(such as `Gopkg.lock`).

`go` `test` `-cover` now prints coverage summaries
for covered packages that do not have their own test files. Prior to Go 1.22 a
`go` `test` `-cover` run for such a package would
report

`?     mymod/mypack    [no test files]`

and now with Go 1.22, functions in the package are treated as uncovered:

`mymod/mypack    coverage: 0.0% of statements`

Note that if a package contains no executable code at all, we can't report
a meaningful coverage percentage; for such packages the `go` tool
will continue to report that there are no test files.

`go` build commands that invoke the linker now error out if an
external (C) linker will be used but cgo is not enabled. (The Go runtime
requires cgo support to ensure that it is compatible with any additional
libraries added by the C linker.)

### Trace

The `trace` tool's web UI has been gently refreshed as part of the
work to support the new tracer, resolving several issues and improving the
readability of various sub-pages.
The web UI now supports exploring traces in a thread-oriented view.
The trace viewer also now displays the full duration of all system calls.
\
These improvements only apply for viewing traces produced by programs built with
Go 1.22 or newer.
A future release will bring some of these improvements to traces produced by older
version of Go.

### Vet

#### References to loop variables

The behavior of the `vet` tool has changed to match
the new semantics (see above) of loop variables in Go 1.22.
When analyzing a file that requires Go 1.22 or newer
(due to its go.mod file or a per-file build constraint),
`vet` no longer reports references to
loop variables from within a function literal that
might outlive the iteration of the loop.
In Go 1.22, loop variables are created anew for each iteration,
so such references are no longer at risk of using a variable
after it has been updated by the loop.

#### New warnings for missing values after append

The `vet` tool now reports calls to
[`append`](/pkg/builtin/#append) that pass
no values to be appended to the slice, such as `slice = append(slice)`.
Such a statement has no effect, and experience has shown that is nearly always a mistake.

#### New warnings for deferring `time.Since`

The vet tool now reports a non-deferred call to
[`time.Since(t)`](/pkg/time/#Since) within a `defer` statement.
This is equivalent to calling `time.Now().Sub(t)` before the `defer` statement,
not when the deferred function is called. In nearly all cases, the correct code
requires deferring the `time.Since` call. For example:

	t := time.Now()
	defer log.Println(time.Since(t)) // non-deferred call to time.Since
	tmp := time.Since(t); defer log.Println(tmp) // equivalent to the previous defer

	defer func() {
	  log.Println(time.Since(t)) // a correctly deferred call to time.Since
	}()

#### New warnings for mismatched key-value pairs in `log/slog` calls

The vet tool now reports invalid arguments in calls to functions and methods
in the structured logging package, [`log/slog`](/pkg/log/slog),
that accept alternating key/value pairs.
It reports calls where an argument in a key position is neither a
`string` nor a `slog.Attr`, and where a final key is missing its value.

---
Source: The Go project, https://go.dev/doc/go1.22. Licence: BSD 3-Clause, text CC BY 4.0.

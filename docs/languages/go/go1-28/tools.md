# DRAFT RELEASE NOTES: Tools

### Build speed

The `go` command and the compiler employ an optimization
called "[early export](/issue/15734)" to reduce the latency on
the critical path of the build: as soon as the compiler has finished
type checking, it writes the export data and notifies the build
system, which unblocks the next downstream compilation without waiting
for the compiler to finish its main task of generating object code.

In addition, the compiler does [less work](/cl/856943) when compiling generics
and creates roughly 20% smaller object files on average.

Based on these and many other optimizations, builds are typically
about 20% faster in Go 1.28.

### Go command

The `GOFIPS140=certified` alias now selects v1.26.0 of the
[FIPS 140-3 Go Cryptographic Module](/doc/security/fips140), which obtained
[CMVP Certificate #5581](https://csrc.nist.gov/projects/cryptographic-module-validation-program/certificate/5581).

The `GOAMD64` environment variable now accepts a new value `local`,
which selects the highest microarchitecture level (`v1`–`v4`) supported by
the local CPU.

When verifying signatures from `sum.golang.org`, the Go command now requires an
ML-DSA-44 signature in addition to the existing Ed25519 signature. Setting
`GOSUMDB` to explicitly use only the Ed25519 key
(`GOSUMDB=sum.golang.org+033de0ae+Ac4zctda0e5eza+HJyk9SxEdh+s3Ux18htTTAD8OuAn8`)
restores the previous behavior.

The `go` command now trims the build cache more promptly when triggered by size
growth, removing entries that have not been reused, in addition to the existing
time-based trimming.
On Linux, the `go` command now does a best effort detection of a nearly full disk
to trigger trimming the cache and skip caching new object files.
This can be disabled by setting `GOEXPERIMENT=notrimbuildcache`.

Passing `-h` or `-help` to a `go` subcommand now prints the command's flags and
their descriptions.

### Restricted build mode

The new `GORESTRICTEDBUILD` environment variable (default `0`) can be set to
`1` to run `go build`, `go install`, `go list`, `go vet`, `go fix`, and
`go test -c` in a restricted mode that prevents direct invocation of external
VCS and C toolchain binaries. This mode is intended to reduce the risk of
arbitrary code execution when building or inspecting untrusted Go modules.

When `GORESTRICTEDBUILD=1` is set, these commands force `CGO_ENABLED=0` (unless
[`CGO_ENABLED=bindings`](#cgo) is explicitly set), require internal linking, set
`-buildvcs=false` (rejecting `-buildvcs=true`), disallow VCS module fetches,
and reject non-standard `.syso` files and C-dependent build options.

`GORESTRICTEDBUILD=1` is not a sandbox and is not designed to prevent explicit
execution of untrusted code. It does not restrict commands that intentionally
execute code, such as `go run`, `go test` (without `-c`), `go generate`, or
`go tool`, nor does it override explicitly configured external commands or
toolchain selection (such as `-toolexec`, `-vettool`, `-fixtool`, `GOCACHEPROG`,
or `GOTOOLCHAIN`). See `go help environment` for more information.

### Cgo

Go 1.28 introduces a new experimental mechanism for Go to interoperate with
C libraries, which can be enabled by setting `GOEXPERIMENT=cgobindings`, together
with `CGO_ENABLED=bindings` or `CGO_ENABLED=1`.
Using this mechanism, a Go package without other C code can call into a precompiled C library
without the need for a C toolchain at Go build time. Please try this new mode if it
is suitable for your cgo use cases.
The experimental binding definitions and [`runtime/cgo`](/pkg/runtime/cgo) changes
are subject to change in the future.

To support this feature, the `runtime/cgo` package has been written so that it
also can be built without a C toolchain, and so that a full build in the experimental
`cgobindings` mode can be done without a C toolchain. (`runtime/cgo` still
requires a C toolchain when built with C sanitizers, but not when built with the Go
race detector.) Please file an issue if you notice any regressions with this new
implementation. You may set `GOEXPERIMENT=noruntimecgopurego` to disable it.

### `go test`: workspace-defined vet checks

This release includes a preview of a new way to publish and share
automated guardrails without the need for explicit coordination across
projects or centralized changes to the Go toolchain.
This experimental [feature](/issue/82464), planned for Go 1.29, allows
Go packages to declare additional static analyzers that `go test`
should automatically run when testing either the package itself, or
other packages that import it.
This makes it easy to statically enforce your project's internal
"housekeeping" invariants or detect misuse of its API by clients
across the Go ecosystem.

When your environment includes `GOEXPERIMENT=vetfiles`, `go test` will
read `go.vet` files in your project that specify additional
[analyzers](#go_analysis) and the packages on which they should be run.
Consider this example from the root directory of the hypothetical
`example.com/db` module, which provides a database:

```
// analyzers for the database
enable ./...     example.com/db/internal/check.Housekeeping[*]
enable importers example.com/db/internal/check.SQLQuery
```

The first declaration
causes the entire `Housekeeping` suite of analyzers to be run over all
packages of the `example.com/db` module; these analyzers help enforce
internal invariants of the database itself.
The second declaration causes the `SQLQuery` analyzer to run over all
packages that transitively import the `example.com/db` package.
This allows the maintainers of the database to point out mistakes in
their clients' use of the database's SQL query interface, in much the
same way as `go vet` points out mistakes in calls to the `fmt.Printf`
function.

For more information, read the proposed
[design](https://go.googlesource.com/proposal/+/refs/changes/01/859301/6/design/82464-go-test-analyzers.md).
We welcome your feedback.

### `go doc`

`go doc` no longer rewrites ASCII quote sequences (`''`, ``` `` ```) in doc
comments into Unicode smart quotes.

### `go fix`

The `go fix` command contains several new analyzers:

- [`importcomment`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/modernize#hdr-Analyzer_importcomment) removes comments after `package` declarations
that provide the complete import path; they have been obsolete since Go 1.11 introduced modules.

- [`reflecttypeassert`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/modernize#hdr-Analyzer_reflecttypeassert) suggests replacing two-valued type assertions on the
result of `(reflect.Value).Interface` (`x, ok := v.Interface().(T)`) with
`reflect.TypeAssert[T](v)`, added in Go 1.25, which avoids allocating the
intermediate interface value.

- [`slicesclip`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/modernize#hdr-Analyzer_slicesclip) suggests replacing full slice expressions of the
form `x[:len(x):len(x)]`, which clip a slice's capacity to its length,
with the equivalent and more readable `slices.Clip(x)`, added in Go 1.21.

- [`stringintconv`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/stringintconv) suggests replacing conversions of the form `string(x)`, where
`x` is an integer type other than rune or byte, with an equivalent form:
`string(rune(x))`, or `fmt.Sprintf("%c", x)`. As of Go 1.28, such conversions
are rejected by the compiler in files whose Go version is go1.28 or later.

The existing `omitzero` analyzer was removed because it deletes `omitempty` tags, which
were ignored in `encoding/json` but are read in `encoding/json/v2`.

### `go vet`

The new [`scannererr`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/scannererr)
analyzer checks for failure to handle scanner errors after a loop
around [`bufio.Scanner.Scan`](/pkg/bufio#Scanner.Scan), which may cause scanning or I/O errors to
go unreported.

The [`sqlrowserr`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/sqlrowserr)
analyzer performs a similar check for loops around [`sql.Rows.Next`](/pkg/database/sql#Rows.Next),
so that iteration errors are correctly distinguished from a smaller result.

The [`printf`](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/printf)
analyzer now reports formatting a pointer or channel value with `%d`
(for files targeting Go 1.27 or later).

### `go fmt`

`cmd/gofmt` and `go fmt` no longer rewrite ASCII quote sequences (`''`, ``` `` ```) in doc
comments into Unicode smart quotes.

### Test2json

When invoked with a command (`go tool test2json cmd...`), `test2json` now
synthesizes an `"output"` JSON event if the command exits with a non-zero
status, matching the output of `go test -json`.

### Changes to type export data

The large majority of Go users are unaffected by this change, but for
authors of build systems or analysis tools that might be doing
manual inspection of compiler archives or other bespoke decoding of export data,
some updates may be needed.

This release includes a major overhaul of type export data,
which is the binary file format used to serialize the type information for a
package. Export data enables separate compilation: it allows the
compiler to emit just a summary of the API of a lower-level package
then later use that summary when compiling a higher-level package that
imports it.

Historically, we have provided a measure of interoperation between the
two different forms of export data produced by the compiler and by
Go's standard library type checker `go/types`, whose export data could
be read and written using the
[`golang.org/x/tools/go/gcexportdata`](https://pkg.go.dev/golang.org/x/tools/go/gcexportdata)
package.
However, this compatibility imposed a major drag on compiler developers.
This release [decouples](/issue/69491) the two formats so that the compiler's
("unified") format is internal, produced and consumed only by
the compiler, using an unstable protocol that allows it to be easily
changed by compiler developers at any time.
The `gcexportdata` package will no longer be able to read this format.

The standard library includes a new package,
[`go/types/exportdata`](/pkg/go/types/exportdata), which provides
functions to encode and decode
[`types.Package`](/pkg/go/types#Package) data structures in the
stable, versioned ("indexed") format. (The standard library previously
provided the ability to decode this format via the largely deprecated
[`go/importer`](/pkg/go/importer) package; the ability to encode is new.)
All our public interfaces use this format.
The `go list -export` command, which writes and reports the location
of a file of export data for each listed package, uses this format.
So too does the standard `go/importer` package,
and the `golang.org/x/tools/go/gcexportdata` package
(though neither of these should be used in new code).

The `go/types/exportdata` package also exposes the first public
interface for writing export data in "shallow" form, which may be more
efficient for interactive-latency applications such as gopls; see the
package documentation for details. And it encodes source positions
losslessly; previously, line numbers were preserved, but both column
numbers and the effects of [`//line` directives](/wiki/Comments#line)
were not.

As part of this work, the algorithm for computing build IDs as
reported by `go list` has changed and might no longer agree
with build IDs produced by `go build`.
Importantly, build IDs are still deterministic, and any change to
the input source causes the build ID to change.
Note that the specific algorithm by which each tool reports its build ID is
unspecified, and the two are allowed to differ.

---
Source: The Go project, https://go.dev/doc/go1.28. Licence: BSD 3-Clause, text CC BY 4.0.

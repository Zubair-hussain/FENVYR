# Profile-guided optimization: Building with PGO

The standard approach to building is to store a pprof CPU profile with filename `default.pgo` in the main package directory of the profiled binary.
By default, `go build` will detect `default.pgo` files automatically and enable PGO.

Committing profiles directly in the source repository is recommended as profiles are an input to the build important for reproducible (and performant!) builds.
Storing alongside the source simplifies the build experience as there are no additional steps to get the profile beyond fetching the source.

For more complex scenarios, the `go build -pgo` flag controls PGO profile selection.
This flag defaults to `-pgo=auto` for the `default.pgo` behavior described above.
Setting the flag to `-pgo=off` disables PGO optimizations entirely.

If you cannot use `default.pgo` (e.g., different profiles for different scenarios of one binary, unable to store profile with source, etc), you may directly pass a path to the profile to use (e.g., `go build -pgo=/tmp/foo.pprof`).

_Note: A path passed to `-pgo` applies to all main packages.
e.g., `go build -pgo=/tmp/foo.pprof ./cmd/foo ./cmd/bar` applies `foo.pprof` to both binaries `foo` and `bar`, which is often not what you want.
Usually different binaries should have different profiles, passed via separate `go build` invocations._

_Note: Before Go 1.21, the default is `-pgo=off`. PGO must be explicitly enabled._

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.

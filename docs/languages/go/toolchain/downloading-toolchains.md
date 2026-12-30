# Introduction: Downloading toolchains

When using `GOTOOLCHAIN=auto` or `GOTOOLCHAIN=+auto`, the Go command
downloads newer toolchains as needed.
These toolchains are packaged as special modules
with module path `golang.org/toolchain`
and version `v0.0.1-goVERSION.GOOS-GOARCH`.
Toolchains are downloaded like any other module,
meaning that toolchain downloads can be proxied by setting `GOPROXY`
and have their checksums checked by the Go checksum database.
Because the specific toolchain used depends on the system's own
default toolchain as well as the local operating system and architecture (GOOS and GOARCH),
it is not practical to write toolchain module checksums to `go.sum`.
Instead, toolchain downloads fail for lack of verification if `GOSUMDB=off`.
`GOPRIVATE` and `GONOSUMDB` patterns do not apply to the toolchain downloads.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.

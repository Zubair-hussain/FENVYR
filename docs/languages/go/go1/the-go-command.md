# Introduction to Go 1: The go command

Go 1 introduces the [go command](/cmd/go/), a tool for fetching,
building, and installing Go packages and commands. The `go` command
does away with makefiles, instead using Go source code to find dependencies and
determine build conditions. Most existing Go programs will no longer require
makefiles to be built.

See [How to Write Go Code](/doc/code.html) for a primer on the
`go` command and the [go command documentation](/cmd/go/)
for the full details.

_Updating_:
Projects that depend on the Go project's old makefile-based build
infrastructure (`Make.pkg`, `Make.cmd`, and so on) should
switch to using the `go` command for building Go code and, if
necessary, rewrite their makefiles to perform any auxiliary build tasks.

---
Source: The Go project, https://go.dev/doc/go1. Licence: BSD 3-Clause, text CC BY 4.0.

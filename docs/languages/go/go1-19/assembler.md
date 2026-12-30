# Introduction to Go 1.19: Assembler

Like the compiler, the assembler now requires the
`-p=importpath` flag to build a linkable object file.
This is already supplied by the `go` command. Any other
build systems that invoke the Go assembler directly will need to
make sure they pass this flag as well.

---
Source: The Go project, https://go.dev/doc/go1.19. Licence: BSD 3-Clause, text CC BY 4.0.

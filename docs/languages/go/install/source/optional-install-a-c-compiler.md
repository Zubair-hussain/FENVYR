# Installing Go from source: (Optional) Install a C compiler

To build a Go installation
with `cgo` support, which permits Go
programs to import C libraries, a C compiler such as `gcc`
or `clang` must be installed first. Do this using whatever
installation method is standard on the system.

To build without `cgo`, set the environment variable
`CGO_ENABLED=0` before running `all.bash` or
`make.bash`.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.

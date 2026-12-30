# Introduction: Requirements

The race detector requires cgo to be enabled, and on non-Darwin
  systems requires an installed C compiler.
  The race detector supports
  `linux/amd64`, `linux/ppc64le`,
  `linux/arm64`, `linux/s390x`,
  `linux/loong64`, `freebsd/amd64`,
  `netbsd/amd64`, `darwin/amd64`,
  `darwin/arm64`, and `windows/amd64`.

  On Windows, the race detector runtime is sensitive to the
  version of the C compiler installed; as of Go 1.21, building
  a program with `-race` requires a C compiler that
  incorporates version 8 or later of the `mingw-w64`
  runtime libraries. You can test your C compiler by invoking it
  with the arguments
  `--print-file-name libsynchronization.a`. A newer
  compliant C compiler will print a full path for this library,
  whereas older C compilers will just echo the argument.

---
Source: The Go project, https://go.dev/doc/articles/race_detector. Licence: BSD 3-Clause, text CC BY 4.0.

# Introduction to Go 1.25: Compiler

### `nil` pointer bug

This release fixes a [compiler bug](/issue/72860), introduced in Go 1.21, that
could incorrectly delay nil pointer checks. Programs like the following, which
used to execute successfully (incorrectly), will now (correctly) panic with a
nil-pointer exception:

```
package main

import "os"

func main() {
	f, err := os.Open("nonExistentFile")
	name := f.Name()
	if err != nil {
		return
	}
	println(name)
}
```

This program is incorrect because it uses the result of `os.Open` before
checking the error. If `err` is non-nil, then the `f` result may be nil, in
which case `f.Name()` should panic. However, in Go versions 1.21 through 1.24,
the compiler incorrectly delayed the nil check until *after* the error check,
causing the program to execute successfully, in violation of the Go spec. In Go
1.25, it will no longer run successfully. If this change is affecting your code,
the solution is to put the non-nil error check earlier in your code, preferably
immediately after the error-generating statement.

### DWARF5 support

The compiler and linker in Go 1.25 now generate debug information
using [DWARF version 5](https://dwarfstd.org/dwarf5std.html). The
newer DWARF version reduces the space required for debugging
information in Go binaries, and reduces the time for linking,
especially for large Go binaries.
DWARF 5 generation can be disabled by setting the environment
variable `GOEXPERIMENT=nodwarf5` at build time
(this fallback may be removed in a future Go release).

### Faster slices

The compiler can now allocate the backing store for slices on the
stack in more situations, which improves performance. This change has
the potential to amplify the effects of incorrect
[unsafe.Pointer](/pkg/unsafe#Pointer) usage, see for example [issue
73199](/issue/73199). In order to track down these problems, the
[bisect tool](https://pkg.go.dev/golang.org/x/tools/cmd/bisect) can be
used to find the allocation causing trouble using the
`-compile=variablemake` flag. All such new stack allocations can also
be turned off using `-gcflags=all=-d=variablemakehash=n`.

---
Source: The Go project, https://go.dev/doc/go1.25. Licence: BSD 3-Clause, text CC BY 4.0.

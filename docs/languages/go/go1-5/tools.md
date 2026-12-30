# Introduction to Go 1.5: Tools

### Translating

As part of the process to eliminate C from the tree, the compiler and
linker were translated from C to Go.
It was a genuine (machine assisted) translation, so the new programs are essentially
the old programs translated rather than new ones with new bugs.
We are confident the translation process has introduced few if any new bugs,
and in fact uncovered a number of previously unknown bugs, now fixed.

The assembler is a new program, however; it is described below.

### Renaming

The suites of programs that were the compilers (`6g`, `8g`, etc.),
the assemblers (`6a`, `8a`, etc.),
and the linkers (`6l`, `8l`, etc.)
have each been consolidated into a single tool that is configured
by the environment variables `GOOS` and `GOARCH`.
The old names are gone; the new tools are available through the `go` `tool`
mechanism as `go tool compile`,
`go tool asm`,
`and go tool link`.
Also, the file suffixes `.6`, `.8`, etc. for the
intermediate object files are also gone; now they are just plain `.o` files.

For example, to build and link a program on amd64 for Darwin
using the tools directly, rather than through `go build`,
one would run:

	$ export GOOS=darwin GOARCH=amd64
	$ go tool compile program.go
	$ go tool link program.o

### Moving

Because the [`go/types`](/pkg/go/types/) package
has now moved into the main repository (see below),
the [`vet`](/cmd/vet) and
[`cover`](/cmd/cover)
tools have also been moved.
They are no longer maintained in the external `golang.org/x/tools` repository,
although (deprecated) source still resides there for compatibility with old releases.

### Compiler

As described above, the compiler in Go 1.5 is a single Go program,
translated from the old C source, that replaces `6g`, `8g`,
and so on.
Its target is configured by the environment variables `GOOS` and `GOARCH`.

The 1.5 compiler is mostly equivalent to the old,
but some internal details have changed.
One significant change is that evaluation of constants now uses
the [`math/big`](/pkg/math/big/) package
rather than a custom (and less well tested) implementation of high precision
arithmetic.
We do not expect this to affect the results.

For the amd64 architecture only, the compiler has a new option, `-dynlink`,
that assists dynamic linking by supporting references to Go symbols
defined in external shared libraries.

### Assembler

Like the compiler and linker, the assembler in Go 1.5 is a single program
that replaces the suite of assemblers (`6a`,
`8a`, etc.) and the environment variables
`GOARCH` and `GOOS`
configure the architecture and operating system.
Unlike the other programs, the assembler is a wholly new program
written in Go.

The new assembler is very nearly compatible with the previous
ones, but there are a few changes that may affect some
assembler source files.
See the updated [assembler guide](/doc/asm)
for more specific information about these changes. In summary:

First, the expression evaluation used for constants is a little
different.
It now uses unsigned 64-bit arithmetic and the precedence
of operators (`+`, `-`, `<<`, etc.)
comes from Go, not C.
We expect these changes to affect very few programs but
manual verification may be required.

Perhaps more important is that on machines where
`SP` or `PC` is only an alias
for a numbered register,
such as `R13` for the stack pointer and
`R15` for the hardware program counter
on ARM,
a reference to such a register that does not include a symbol
is now illegal.
For example, `SP` and `4(SP)` are
illegal but `sym+4(SP)` is fine.
On such machines, to refer to the hardware register use its
true `R` name.

One minor change is that some of the old assemblers
permitted the notation

	constant=value

to define a named constant.
Since this is always possible to do with the traditional
C-like `#define` notation, which is still
supported (the assembler includes an implementation
of a simplified C preprocessor), the feature was removed.

### Linker

The linker in Go 1.5 is now one Go program,
that replaces `6l`, `8l`, etc.
Its operating system and instruction set are specified
by the environment variables `GOOS` and `GOARCH`.

There are several other changes.
The most significant is the addition of a `-buildmode` option that
expands the style of linking; it now supports
situations such as building shared libraries and allowing other languages
to call into Go libraries.
Some of these were outlined in a [design document](/s/execmodes).
For a list of the available build modes and their use, run

	$ go help buildmode

Another minor change is that the linker no longer records build time stamps in
the header of Windows executables.
Also, although this may be fixed, Windows cgo executables are missing some
DWARF information.

Finally, the `-X` flag, which takes two arguments,
as in

	-X importpath.name value

now also accepts a more common Go flag style with a single argument
that is itself a `name=value` pair:

	-X importpath.name=value

Although the old syntax still works, it is recommended that uses of this
flag in scripts and the like be updated to the new form.

### Go command

The [`go`](/cmd/go) command's basic operation
is unchanged, but there are a number of changes worth noting.

The previous release introduced the idea of a directory internal to a package
being unimportable through the `go` command.
In 1.4, it was tested with the introduction of some internal elements
in the core repository.
As suggested in the [design document](/s/go14internal),
that change is now being made available to all repositories.
The rules are explained in the design document, but in summary any
package in or under a directory named `internal` may
be imported by packages rooted in the same subtree.
Existing packages with directory elements named `internal` may be
inadvertently broken by this change, which was why it was advertised
in the last release.

Another change in how packages are handled is the experimental
addition of support for "vendoring".
For details, see the documentation for the [`go` command](/cmd/go/#hdr-Vendor_Directories)
and the [design document](/s/go15vendor).

There have also been several minor changes.
Read the [documentation](/cmd/go) for full details.

  - SWIG support has been updated such that
    `.swig` and `.swigcxx`
    now require SWIG 3.0.6 or later.
  - The `install` subcommand now removes the
    binary created by the `build` subcommand
    in the source directory, if present,
    to avoid problems having two binaries present in the tree.
  - The `std` (standard library) wildcard package name
    now excludes commands.
    A new `cmd` wildcard covers the commands.
  - A new `-asmflags` build option
    sets flags to pass to the assembler.
    However,
    the `-ccflags` build option has been dropped;
    it was specific to the old, now deleted C compiler .
  - A new `-buildmode` build option
    sets the build mode, described above.
  - A new `-pkgdir` build option
    sets the location of installed package archives,
    to help isolate custom builds.
  - A new `-toolexec` build option
    allows substitution of a different command to invoke
    the compiler and so on.
    This acts as a custom replacement for `go tool`.
  - The `test` subcommand now has a `-count`
    flag to specify how many times to run each test and benchmark.
    The [`testing`](/pkg/testing/) package
    does the work here, through the `-test.count` flag.
  - The `generate` subcommand has a couple of new features.
    The `-run` option specifies a regular expression to select which directives
    to execute; this was proposed but never implemented in 1.4.
    The executing pattern now has access to two new environment variables:
    `$GOLINE` returns the source line number of the directive
    and `$DOLLAR` expands to a dollar sign.
  - The `get` subcommand now has a `-insecure`
    flag that must be enabled if fetching from an insecure repository, one that
    does not encrypt the connection.

### Go vet command

The [`go tool vet`](/cmd/vet) command now does
more thorough validation of struct tags.

### Trace command

A new tool is available for dynamic execution tracing of Go programs.
The usage is analogous to how the test coverage tool works.
Generation of traces is integrated into `go test`,
and then a separate execution of the tracing tool itself analyzes the results:

	$ go test -trace=trace.out path/to/package
	$ go tool trace [flags] pkg.test trace.out

The flags enable the output to be displayed in a browser window.
For details, run `go tool trace -help`.
There is also a description of the tracing facility in this
[talk](/talks/2015/dynamic-tools.slide)
from GopherCon 2015.

### Go doc command

A few releases back, the `go doc`
command was deleted as being unnecessary.
One could always run "`godoc .`" instead.
The 1.5 release introduces a new [`go doc`](/cmd/doc)
command with a more convenient command-line interface than
`godoc`'s.
It is designed for command-line usage specifically, and provides a more
compact and focused presentation of the documentation for a package
or its elements, according to the invocation.
It also provides case-insensitive matching and
support for showing the documentation for unexported symbols.
For details run "`go help doc`".

### Cgo

When parsing `#cgo` lines,
the invocation `${SRCDIR}` is now
expanded into the path to the source directory.
This allows options to be passed to the
compiler and linker that involve file paths relative to the
source code directory. Without the expansion the paths would be
invalid when the current working directory changes.

Solaris now has full cgo support.

On Windows, cgo now uses external linking by default.

When a C struct ends with a zero-sized field, but the struct itself is
not zero-sized, Go code can no longer refer to the zero-sized field.
Any such references will have to be rewritten.

---
Source: The Go project, https://go.dev/doc/go1.5. Licence: BSD 3-Clause, text CC BY 4.0.

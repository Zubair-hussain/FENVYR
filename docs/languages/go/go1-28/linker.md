# DRAFT RELEASE NOTES: Linker

On macOS and iOS, the linker now supports emitting DWARF debug information
into a separate file in `.dSYM/Contents/Resources/DWARF/`, instead
of combining it into the output binary.
By default, split DWARF is enabled for `-buildmode=c-shared` and
`-buildmode=plugin`, and disabled for executables.
(On macOS, `-buildmode=c-shared` previously defaulted to `-w` to omit DWARF;
it now emits split DWARF by default.)
When split DWARF is enabled, `go build` and `go test -c` output the `.dSYM`
directory alongside the built binary, whereas `go install` does not install
the `.dSYM` directory.
`go clean` removes it along with the binary.

The `.dSYM` directory follows the platform convention used by the C toolchain
and the `dsymutil` tool.
LLDB understands this convention and will load the debug information automatically
from the split DWARF file.
(Note: LLDB does not understand compressed DWARF, so the binary needs to be
built with the `-ldflags=-compressdwarf=0` build option.)

The [`debug/macho.File.DWARF`](/pkg/debug/macho#File.DWARF) method is also
updated to load the debug information from the split DWARF file if available.

A linker command line option `-splitdwarf` can be used to enable or disable
split DWARF.
This option may be removed in a future Go release.

---
Source: The Go project, https://go.dev/doc/go1.28. Licence: BSD 3-Clause, text CC BY 4.0.

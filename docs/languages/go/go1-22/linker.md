# Introduction to Go 1.22: Linker

The linker's `-s` and `-w` flags are now behave more
consistently across all platforms.
The `-w` flag suppresses DWARF debug information generation.
The `-s` flag suppresses symbol table generation.
The `-s` flag also implies the `-w` flag, which can be
negated with `-w=0`.
That is, `-s` `-w=0` will generate a binary with DWARF
debug information generation but without the symbol table.

On ELF platforms, the `-B` linker flag now accepts a special form:
with `-B` `gobuildid`, the linker will generate a GNU
build ID (the ELF `NT_GNU_BUILD_ID` note) derived from the Go
build ID.

On Windows, when building with `-linkmode=internal`, the linker now
preserves SEH information from C object files by copying the `.pdata`
and `.xdata` sections into the final binary.
This helps with debugging and profiling binaries using native tools, such as WinDbg.
Note that until now, C functions' SEH exception handlers were not being honored,
so this change may cause some programs to behave differently.
`-linkmode=external` is not affected by this change, as external linkers
already preserve SEH information.

---
Source: The Go project, https://go.dev/doc/go1.22. Licence: BSD 3-Clause, text CC BY 4.0.

# Setting up and using gccgo: Options

The gccgo compiler supports all GCC options
that are language independent, notably the `-O`
and `-g` options.

The `-fgo-pkgpath=PKGPATH` option may be used to set a
unique prefix for the package being compiled.
This option is automatically used by the go command, but you may want
to use it if you invoke gccgo directly.
This option is intended for use with large
programs that contain many packages, in order to allow multiple
packages to use the same identifier as the package name.
The `PKGPATH` may be any string; a good choice for the
string is the path used to import the package.

The `-I` and `-L` options, which are synonyms
for the compiler, may be used to set the search path for finding
imports.
These options are not needed if you build with the go command.

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.

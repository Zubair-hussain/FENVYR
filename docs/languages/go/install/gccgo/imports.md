# Setting up and using gccgo: Imports

When you compile a file that exports something, the export
information will be stored directly in the object file.
If you build with gccgo directly, rather than with the go command,
then when you import a package, you must tell gccgo how to find the
file.

When you import the package FILE with gccgo,
it will look for the import data in the following files, and use the
first one that it finds.

- `FILE.gox`

- `libFILE.so`

- `libFILE.a`

- `FILE.o`

`FILE.gox`, when used, will typically contain
nothing but export data. This can be generated from
`FILE.o` via

```go
objcopy -j .go_export FILE.o FILE.gox
```

The gccgo compiler will look in the current
directory for import files. In more complex scenarios you
may pass the `-I` or `-L` option to
gccgo. Both options take directories to search. The
`-L` option is also passed to the linker.

The gccgo compiler does not currently (2015-06-15) record
the file name of imported packages in the object file. You must
arrange for the imported data to be linked into the program.
Again, this is not necessary when building with the go command.

```go
gccgo -c mypackage.go              # Exports mypackage
gccgo -c main.go                   # Imports mypackage
gccgo -o main main.o mypackage.o   # Explicitly links with mypackage.o
```

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.

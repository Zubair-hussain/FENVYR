# Setting up and using gccgo: Using gccgo

The gccgo compiler works like other gcc frontends. As of GCC 5 the gccgo
installation also includes a version of the `go` command,
which may be used to build Go programs as described at
https://go.dev/cmd/go.

To compile a file without using the `go` command:

```go
gccgo -c file.go
```

That produces `file.o`. To link files together to form an
executable:

```go
gccgo -o file file.o
```

To run the resulting file, you will need to tell the program where to
find the compiled Go packages. There are a few ways to do this:

-

Set the `LD_LIBRARY_PATH` environment variable:

```go
LD_LIBRARY_PATH=${prefix}/lib/gcc/MACHINE/VERSION
[or]
LD_LIBRARY_PATH=${prefix}/lib64/gcc/MACHINE/VERSION
export LD_LIBRARY_PATH
```

Here `${prefix}` is the `--prefix` option used
when building gccgo. For a binary install this is
normally `/usr`. Whether to use `lib`
or `lib64` depends on the target.
Typically `lib64` is correct for x86_64 systems,
and `lib` is correct for other systems. The idea is to
name the directory where `libgo.so` is found.

-

Passing a `-Wl,-R` option when you link (replace lib with
lib64 if appropriate for your system):

```go
go build -gccgoflags -Wl,-R,${prefix}/lib/gcc/MACHINE/VERSION
[or]
gccgo -o file file.o -Wl,-R,${prefix}/lib/gcc/MACHINE/VERSION
```

-

Use the `-static-libgo` option to link statically against
the compiled packages.

-

Use the `-static` option to do a fully static link (the
default for the `gc` compiler).

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.

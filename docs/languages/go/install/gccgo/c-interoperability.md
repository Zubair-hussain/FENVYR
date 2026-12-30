# Setting up and using gccgo: C Interoperability

When using gccgo there is limited interoperability with C,
or with C++ code compiled using `extern "C"`.

### Types

Basic types map directly: an `int32` in Go is
an `int32_t` in C, an `int64` is
an `int64_t`, etc.
The Go type `int` is an integer that is the same size as a
pointer, and as such corresponds to the C type `intptr_t`.
Go `byte` is equivalent to C `unsigned char`.
Pointers in Go are pointers in C.
A Go `struct` is the same as C `struct` with the
same fields and types.

The Go `string` type is currently defined as a two-element
structure (this is subject to change):

```go
struct __go_string {
  const unsigned char *__data;
  intptr_t __length;
};
```

You can't pass arrays between C and Go. However, a pointer to an
array in Go is equivalent to a C pointer to the
equivalent of the element type.
For example, Go `*[10]int` is equivalent to C `int*`,
assuming that the C pointer does point to 10 elements.

A slice in Go is a structure. The current definition is
(this is subject to change):

```go
struct __go_slice {
  void *__values;
  intptr_t __count;
  intptr_t __capacity;
};
```

The type of a Go function is a pointer to a struct (this is
subject to change). The first field in the
struct points to the code of the function, which will be equivalent to
a pointer to a C function whose parameter types are equivalent, with
an additional trailing parameter. The trailing parameter is the
closure, and the argument to pass is a pointer to the Go function
struct.

When a Go function returns more than one value, the C function returns
a struct. For example, these functions are roughly equivalent:

```go
func GoFunction(int) (int, float64)
struct { int i; float64 f; } CFunction(int, void*)
```

Go `interface`, `channel`, and `map`
types have no corresponding C type (`interface` is a
two-element struct and `channel` and `map` are
pointers to structs in C, but the structs are deliberately undocumented). C
`enum` types correspond to some integer type, but precisely
which one is difficult to predict in general; use a cast. C `union`
types have no corresponding Go type. C `struct` types containing
bitfields have no corresponding Go type. C++ `class` types have
no corresponding Go type.

Memory allocation is completely different between C and Go, as Go uses
garbage collection. The exact guidelines in this area are undetermined,
but it is likely that it will be permitted to pass a pointer to allocated
memory from C to Go. The responsibility of eventually freeing the pointer
will remain with C side, and of course if the C side frees the pointer
while the Go side still has a copy the program will fail. When passing a
pointer from Go to C, the Go function must retain a visible copy of it in
some Go variable. Otherwise the Go garbage collector may delete the
pointer while the C function is still using it.

### Function names

Go code can call C functions directly using a Go extension implemented
in gccgo: a function declaration may be preceded by
`//extern NAME`. For example, here is how the C function
`open` can be declared in Go:

```go
//extern open
func c_open(name *byte, mode int, perm int) int
```

The C function naturally expects a NUL-terminated string, which in
Go is equivalent to a pointer to an array (not a slice!) of
`byte` with a terminating zero byte. So a sample call
from Go would look like (after importing the `syscall` package):

```go
var name = [4]byte{'f', 'o', 'o', 0};
i := c_open(&name[0], syscall.O_RDONLY, 0);
```

(this serves as an example only, to open a file in Go please use Go's
`os.Open` function instead).

Note that if the C function can block, such as in a call
to `read`, calling the C function may block the Go program.
Unless you have a clear understanding of what you are doing, all calls
between C and Go should be implemented through cgo or SWIG, as for
the `gc` compiler.

The name of Go functions accessed from C is subject to change. At present
the name of a Go function that does not have a receiver is
`prefix.package.Functionname`. The prefix is set by
the `-fgo-prefix` option used when the package is compiled;
if the option is not used, the default is `go`.
To call the function from C you must set the name using
a GCC extension.

```go
extern int go_function(int) __asm__ ("myprefix.mypackage.Function");
```

### Automatic generation of Go declarations from C source code

The Go version of GCC supports automatically generating
Go declarations from C code. The facility is rather awkward, and most
users should use the cgo program with
the `-gccgo` option instead.

Compile your C code as usual, and add the option
`-fdump-go-spec=FILENAME`. This will create the
file `FILENAME` as a side effect of the
compilation. This file will contain Go declarations for the types,
variables and functions declared in the C code. C types that can not
be represented in Go will be recorded as comments in the Go code. The
generated file will not have a `package` declaration, but
can otherwise be compiled directly by gccgo.

This procedure is full of unstated caveats and restrictions and we make no
guarantee that it will not change in the future. It is more useful as a
starting point for real Go code than as a regular procedure.

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.

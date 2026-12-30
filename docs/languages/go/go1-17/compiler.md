# Introduction to Go 1.17: Compiler

Go 1.17 implements a new way of passing function arguments and results using
registers instead of the stack.
Benchmarks for a representative set of Go packages and programs show
performance improvements of about 5%, and a typical reduction in
binary size of about 2%.
This is currently enabled for Linux, macOS, and Windows on the
64-bit x86 architecture (the `linux/amd64`,
`darwin/amd64`, and `windows/amd64` ports).

This change does not affect the functionality of any safe Go code
and is designed to have no impact on most assembly code.
It may affect code that violates
the [`unsafe.Pointer`](/pkg/unsafe#Pointer)
rules when accessing function arguments, or that depends on
undocumented behavior involving comparing function code pointers.
To maintain compatibility with existing assembly functions, the
compiler generates adapter functions that convert between the new
register-based calling convention and the previous stack-based
calling convention.
These adapters are typically invisible to users, except that taking
the address of a Go function in assembly code or taking the address
of an assembly function in Go code
using `reflect.ValueOf(fn).Pointer()`
or `unsafe.Pointer` will now return the address of the
adapter.
Code that depends on the value of these code pointers may no longer
behave as expected.
Adapters also may cause a very small performance overhead in two
cases: calling an assembly function indirectly from Go via
a `func` value, and calling Go functions from assembly.

The format of stack traces from the runtime (printed when an uncaught panic
occurs, or when `runtime.Stack` is called) is improved. Previously,
the function arguments were printed as hexadecimal words based on the memory
layout. Now each argument in the source code is printed separately, separated
by commas. Aggregate-typed (struct, array, string, slice, interface, and complex)
arguments are delimited by curly braces. A caveat is that the value of an
argument that only lives in a register and is not stored to memory may be
inaccurate. Function return values (which were usually inaccurate) are no longer
printed.

Functions containing closures can now be inlined.
One effect of this change is that a function with a closure may
produce a distinct closure code pointer for each place that the
function is inlined.
Go function values are not directly comparable, but this change
could reveal bugs in code that uses `reflect`
or `unsafe.Pointer` to bypass this language restriction
and compare functions by code pointer.

### Linker

When the linker uses external linking mode, which is the default
when linking a program that uses cgo, and the linker is invoked
with a `-I` option, the option will now be passed to the
external linker as a `-Wl,--dynamic-linker` option.

---
Source: The Go project, https://go.dev/doc/go1.17. Licence: BSD 3-Clause, text CC BY 4.0.

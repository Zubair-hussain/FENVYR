# Introduction to Go 1.3: Changes to the implementations and tools

### Stack

Go 1.3 has changed the implementation of goroutine stacks away from the old,
"segmented" model to a contiguous model.
When a goroutine needs more stack
than is available, its stack is transferred to a larger single block of memory.
The overhead of this transfer operation amortizes well and eliminates the old "hot spot"
problem when a calculation repeatedly steps across a segment boundary.
Details including performance numbers are in this
[design document](/s/contigstacks).

### Changes to the garbage collector

For a while now, the garbage collector has been _precise_ when examining
values in the heap; the Go 1.3 release adds equivalent precision to values on the stack.
This means that a non-pointer Go value such as an integer will never be mistaken for a
pointer and prevent unused memory from being reclaimed.

Starting with Go 1.3, the runtime assumes that values with pointer type
contain pointers and other values do not.
This assumption is fundamental to the precise behavior of both stack expansion
and garbage collection.
Programs that use [package unsafe](/pkg/unsafe/)
to store integers in pointer-typed values are illegal and will crash if the runtime detects the behavior.
Programs that use [package unsafe](/pkg/unsafe/) to store pointers
in integer-typed values are also illegal but more difficult to diagnose during execution.
Because the pointers are hidden from the runtime, a stack expansion or garbage collection
may reclaim the memory they point at, creating
[dangling pointers](https://en.wikipedia.org/wiki/Dangling_pointer).

_Updating_: Code that uses `unsafe.Pointer` to convert
an integer-typed value held in memory into a pointer is illegal and must be rewritten.
Such code can be identified by `go vet`.

### Map iteration

Iterations over small maps no longer happen in a consistent order.
Go 1 defines that “[The iteration order over maps
is not specified and is not guaranteed to be the same from one iteration to the next.](/ref/spec#For_statements)”
To keep code from depending on map iteration order,
Go 1.0 started each map iteration at a random index in the map.
A new map implementation introduced in Go 1.1 neglected to randomize
iteration for maps with eight or fewer entries, although the iteration order
can still vary from system to system.
This has allowed people to write Go 1.1 and Go 1.2 programs that
depend on small map iteration order and therefore only work reliably on certain systems.
Go 1.3 reintroduces random iteration for small maps in order to flush out these bugs.

_Updating_: If code assumes a fixed iteration order for small maps,
it will break and must be rewritten not to make that assumption.
Because only small maps are affected, the problem arises most often in tests.

### The linker

As part of the general [overhaul](/s/go13linker) to
the Go linker, the compilers and linkers have been refactored.
The linker is still a C program, but now the instruction selection phase that
was part of the linker has been moved to the compiler through the creation of a new
library called `liblink`.
By doing instruction selection only once, when the package is first compiled,
this can speed up compilation of large projects significantly.

_Updating_: Although this is a major internal change, it should have no
effect on programs.

### Status of gccgo

GCC release 4.9 will contain the Go 1.2 (not 1.3) version of gccgo.
The release schedules for the GCC and Go projects do not coincide,
which means that 1.3 will be available in the development branch but
that the next GCC release, 4.10, will likely have the Go 1.4 version of gccgo.

### Changes to the go command

The [`cmd/go`](/cmd/go/) command has several new
features.
The [`go run`](/cmd/go/) and
[`go test`](/cmd/go/) subcommands
support a new `-exec` option to specify an alternate
way to run the resulting binary.
Its immediate purpose is to support NaCl.

The test coverage support of the [`go test`](/cmd/go/)
subcommand now automatically sets the coverage mode to `-atomic`
when the race detector is enabled, to eliminate false reports about unsafe
access to coverage counters.

The [`go test`](/cmd/go/) subcommand
now always builds the package, even if it has no test files.
Previously, it would do nothing if no test files were present.

The [`go build`](/cmd/go/) subcommand
supports a new `-i` option to install dependencies
of the specified target, but not the target itself.

Cross compiling with [`cgo`](/cmd/cgo/) enabled
is now supported.
The CC\_FOR\_TARGET and CXX\_FOR\_TARGET environment
variables are used when running all.bash to specify the cross compilers
for C and C++ code, respectively.

Finally, the go command now supports packages that import Objective-C
files (suffixed `.m`) through cgo.

### Changes to cgo

The [`cmd/cgo`](/cmd/cgo/) command,
which processes `import "C"` declarations in Go packages,
has corrected a serious bug that may cause some packages to stop compiling.
Previously, all pointers to incomplete struct types translated to the Go type `*[0]byte`,
with the effect that the Go compiler could not diagnose passing one kind of struct pointer
to a function expecting another.
Go 1.3 corrects this mistake by translating each different
incomplete struct to a different named type.

Given the C declaration `typedef struct S T` for an incomplete `struct S`,
some Go code used this bug to refer to the types `C.struct_S` and `C.T` interchangeably.
Cgo now explicitly allows this use, even for completed struct types.
However, some Go code also used this bug to pass (for example) a `*C.FILE`
from one package to another.
This is not legal and no longer works: in general Go packages
should avoid exposing C types and names in their APIs.

_Updating_: Code confusing pointers to incomplete types or
passing them across package boundaries will no longer compile
and must be rewritten.
If the conversion is correct and must be preserved,
use an explicit conversion via [`unsafe.Pointer`](/pkg/unsafe/#Pointer).

### SWIG 3.0 required for programs that use SWIG

For Go programs that use SWIG, SWIG version 3.0 is now required.
The [`cmd/go`](/cmd/go) command will now link the
SWIG generated object files directly into the binary, rather than
building and linking with a shared library.

### Command-line flag parsing

In the gc toolchain, the assemblers now use the
same command-line flag parsing rules as the Go flag package, a departure
from the traditional Unix flag parsing.
This may affect scripts that invoke the tool directly.
For example,
`go tool 6a -SDfoo` must now be written
`go tool 6a -S -D foo`.
(The same change was made to the compilers and linkers in [Go 1.1](/doc/go1.1#gc_flag).)

### Changes to godoc

When invoked with the `-analysis` flag,
[godoc](https://godoc.org/golang.org/x/tools/cmd/godoc)
now performs sophisticated static analysis of the code it indexes.
The results of analysis are presented in both the source view and the
package documentation view, and include the call graph of each package
and the relationships between
definitions and references,
types and their methods,
interfaces and their implementations,
send and receive operations on channels,
functions and their callers, and
call sites and their callees.

### Miscellany

The program `misc/benchcmp` that compares
performance across benchmarking runs has been rewritten.
Once a shell and awk script in the main repository, it is now a Go program in the `go.tools` repo.
Documentation is [here](https://godoc.org/golang.org/x/tools/cmd/benchcmp).

For the few of us that build Go distributions, the tool `misc/dist` has been
moved and renamed; it now lives in `misc/makerelease`, still in the main repository.

---
Source: The Go project, https://go.dev/doc/go1.3. Licence: BSD 3-Clause, text CC BY 4.0.

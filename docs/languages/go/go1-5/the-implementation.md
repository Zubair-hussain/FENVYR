# Introduction to Go 1.5: The Implementation

### No more C

The compiler and runtime are now implemented in Go and assembler, without C.
The only C source left in the tree is related to testing or to `cgo`.
There was a C compiler in the tree in 1.4 and earlier.
It was used to build the runtime; a custom compiler was necessary in part to
guarantee the C code would work with the stack management of goroutines.
Since the runtime is in Go now, there is no need for this C compiler and it is gone.
Details of the process to eliminate C are discussed [elsewhere](/s/go13compiler).

The conversion from C was done with the help of custom tools created for the job.
Most important, the compiler was actually moved by automatic translation of
the C code into Go.
It is in effect the same program in a different language.
It is not a new implementation
of the compiler so we expect the process will not have introduced new compiler
bugs.
An overview of this process is available in the slides for
[this presentation](/talks/2015/gogo.slide).

### Compiler and tools

Independent of but encouraged by the move to Go, the names of the tools have changed.
The old names `6g`, `8g` and so on are gone; instead there
is just one binary, accessible as `go` `tool` `compile`,
that compiles Go source into binaries suitable for the architecture and operating system
specified by `$GOARCH` and `$GOOS`.
Similarly, there is now one linker (`go` `tool` `link`)
and one assembler (`go` `tool` `asm`).
The linker was translated automatically from the old C implementation,
but the assembler is a new native Go implementation discussed
in more detail below.

Similar to the drop of the names `6g`, `8g`, and so on,
the output of the compiler and assembler are now given a plain `.o` suffix
rather than `.8`, `.6`, etc.

### Garbage collector

The garbage collector has been re-engineered for 1.5 as part of the development
outlined in the [design document](/s/go14gc).
Expected latencies are much lower than with the collector
in prior releases, through a combination of advanced algorithms,
better [scheduling](/s/go15gcpacing) of the collector,
and running more of the collection in parallel with the user program.
The "stop the world" phase of the collector
will almost always be under 10 milliseconds and usually much less.

For systems that benefit from low latency, such as user-responsive web sites,
the drop in expected latency with the new collector may be important.

Details of the new collector were presented in a
[talk](/talks/2015/go-gc.pdf) at GopherCon 2015.

### Runtime

In Go 1.5, the order in which goroutines are scheduled has been changed.
The properties of the scheduler were never defined by the language,
but programs that depend on the scheduling order may be broken
by this change.
We have seen a few (erroneous) programs affected by this change.
If you have programs that implicitly depend on the scheduling
order, you will need to update them.

Another potentially breaking change is that the runtime now
sets the default number of threads to run simultaneously,
defined by `GOMAXPROCS`, to the number
of cores available on the CPU.
In prior releases the default was 1.
Programs that do not expect to run with multiple cores may
break inadvertently.
They can be updated by removing the restriction or by setting
`GOMAXPROCS` explicitly.
For a more detailed discussion of this change, see
the [design document](/s/go15gomaxprocs).

### Build

Now that the Go compiler and runtime are implemented in Go, a Go compiler
must be available to compile the distribution from source.
Thus, to build the Go core, a working Go distribution must already be in place.
(Go programmers who do not work on the core are unaffected by this change.)
Any Go 1.4 or later distribution (including `gccgo`) will serve.
For details, see the [design document](/s/go15bootstrap).

---
Source: The Go project, https://go.dev/doc/go1.5. Licence: BSD 3-Clause, text CC BY 4.0.

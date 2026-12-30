# Introduction to Go 1.4: Changes to the implementations and tools

### Changes to the runtime

Prior to Go 1.4, the runtime (garbage collector, concurrency support, interface management,
maps, slices, strings, ...) was mostly written in C, with some assembler support.
In 1.4, much of the code has been translated to Go so that the garbage collector can scan
the stacks of programs in the runtime and get accurate information about what variables
are active.
This change was large but should have no semantic effect on programs.

This rewrite allows the garbage collector in 1.4 to be fully precise,
meaning that it is aware of the location of all active pointers in the program.
This means the heap will be smaller as there will be no false positives keeping non-pointers alive.
Other related changes also reduce the heap size, which is smaller by 10%-30% overall
relative to the previous release.

A consequence is that stacks are no longer segmented, eliminating the "hot split" problem.
When a stack limit is reached, a new, larger stack is allocated, all active frames for
the goroutine are copied there, and any pointers into the stack are updated.
Performance can be noticeably better in some cases and is always more predictable.
Details are available in [the design document](/s/contigstacks).

The use of contiguous stacks means that stacks can start smaller without triggering performance issues,
so the default starting size for a goroutine's stack in 1.4 has been reduced from 8192 bytes to 2048 bytes.

As preparation for the concurrent garbage collector scheduled for the 1.5 release,
writes to pointer values in the heap are now done by a function call,
called a write barrier, rather than directly from the function updating the value.
In this next release, this will permit the garbage collector to mediate writes to the heap while it is running.
This change has no semantic effect on programs in 1.4, but was
included in the release to test the compiler and the resulting performance.

The implementation of interface values has been modified.
In earlier releases, the interface contained a word that was either a pointer or a one-word
scalar value, depending on the type of the concrete object stored.
This implementation was problematical for the garbage collector,
so as of 1.4 interface values always hold a pointer.
In running programs, most interface values were pointers anyway,
so the effect is minimal, but programs that store integers (for example) in
interfaces will see more allocations.

As of Go 1.3, the runtime crashes if it finds a memory word that should contain
a valid pointer but instead contains an obviously invalid pointer (for example, the value 3).
Programs that store integers in pointer values may run afoul of this check and crash.
In Go 1.4, setting the [`GODEBUG`](/pkg/runtime/) variable
`invalidptr=0` disables
the crash as a workaround, but we cannot guarantee that future releases will be
able to avoid the crash; the correct fix is to rewrite code not to alias integers and pointers.

### Assembly

The language accepted by the assemblers `cmd/5a`, `cmd/6a`
and `cmd/8a` has had several changes,
mostly to make it easier to deliver type information to the runtime.

First, the `textflag.h` file that defines flags for `TEXT` directives
has been copied from the linker source directory to a standard location so it can be
included with the simple directive

	#include "textflag.h"

The more important changes are in how assembler source can define the necessary
type information.
For most programs it will suffice to move data
definitions (`DATA` and `GLOBL` directives)
out of assembly into Go files
and to write a Go declaration for each assembly function.
The [assembly document](/doc/asm#runtime) describes what to do.

_Updating_:
Assembly files that include `textflag.h` from its old
location will still work, but should be updated.
For the type information, most assembly routines will need no change,
but all should be examined.
Assembly source files that define data,
functions with non-empty stack frames, or functions that return pointers
need particular attention.
A description of the necessary (but simple) changes
is in the [assembly document](/doc/asm#runtime).

More information about these changes is in the [assembly document](/doc/asm).

### Status of gccgo

The release schedules for the GCC and Go projects do not coincide.
GCC release 4.9 contains the Go 1.2 version of gccgo.
The next release, GCC 5, will likely have the Go 1.4 version of gccgo.

### Internal packages

Go's package system makes it easy to structure programs into components with clean boundaries,
but there are only two forms of access: local (unexported) and global (exported).
Sometimes one wishes to have components that are not exported,
for instance to avoid acquiring clients of interfaces to code that is part of a public repository
but not intended for use outside the program to which it belongs.

The Go language does not have the power to enforce this distinction, but as of Go 1.4 the
[`go`](/cmd/go/) command introduces
a mechanism to define "internal" packages that may not be imported by packages outside
the source subtree in which they reside.

To create such a package, place it in a directory named `internal` or in a subdirectory of a directory
named internal.
When the `go` command sees an import of a package with `internal` in its path,
it verifies that the package doing the import
is within the tree rooted at the parent of the `internal` directory.
For example, a package `.../a/b/c/internal/d/e/f`
can be imported only by code in the directory tree rooted at `.../a/b/c`.
It cannot be imported by code in `.../a/b/g` or in any other repository.

For Go 1.4, the internal package mechanism is enforced for the main Go repository;
from 1.5 and onward it will be enforced for any repository.

Full details of the mechanism are in
[the design document](/s/go14internal).

### Canonical import paths

Code often lives in repositories hosted by public services such as `github.com`,
meaning that the import paths for packages begin with the name of the hosting service,
`github.com/rsc/pdf` for example.
One can use
[an existing mechanism](/cmd/go/#hdr-Remote_import_paths)
to provide a "custom" or "vanity" import path such as
`rsc.io/pdf`, but
that creates two valid import paths for the package.
That is a problem: one may inadvertently import the package through the two
distinct paths in a single program, which is wasteful;
miss an update to a package because the path being used is not recognized to be
out of date;
or break clients using the old path by moving the package to a different hosting service.

Go 1.4 introduces an annotation for package clauses in Go source that identify a canonical
import path for the package.
If an import is attempted using a path that is not canonical,
the [`go`](/cmd/go/) command
will refuse to compile the importing package.

The syntax is simple: put an identifying comment on the package line.
For our example, the package clause would read:

	package pdf // import "rsc.io/pdf"

With this in place,
the `go` command will
refuse to compile a package that imports `github.com/rsc/pdf`,
ensuring that the code can be moved without breaking users.

The check is at build time, not download time, so if `go` `get`
fails because of this check, the mis-imported package has been copied to the local machine
and should be removed manually.

To complement this new feature, a check has been added at update time to verify
that the local package's remote repository matches that of its custom import.
The `go` `get` `-u` command will fail to
update a package if its remote repository has changed since it was first
downloaded.
The new `-f` flag overrides this check.

Further information is in
[the design document](/s/go14customimport).

### Import paths for the subrepositories

The Go project subrepositories (`code.google.com/p/go.tools` and so on)
are now available under custom import paths replacing `code.google.com/p/go.` with `golang.org/x/`,
as in `golang.org/x/tools`.
We will add canonical import comments to the code around June 1, 2015,
at which point Go 1.4 and later will stop accepting the old `code.google.com` paths.

_Updating_: All code that imports from subrepositories should change
to use the new `golang.org` paths.
Go 1.0 and later can resolve and import the new paths, so updating will not break
compatibility with older releases.
Code that has not updated will stop compiling with Go 1.4 around June 1, 2015.

### The go generate subcommand

The [`go`](/cmd/go/) command has a new subcommand,
[`go generate`](/cmd/go/#hdr-Generate_Go_files_by_processing_source),
to automate the running of tools to generate source code before compilation.
For example, it can be used to run the [`yacc`](/cmd/yacc)
compiler-compiler on a `.y` file to produce the Go source file implementing the grammar,
or to automate the generation of `String` methods for typed constants using the new
[stringer](https://godoc.org/golang.org/x/tools/cmd/stringer)
tool in the `golang.org/x/tools` subrepository.

For more information, see the
[design document](/s/go1.4-generate).

### Change to file name handling

Build constraints, also known as build tags, control compilation by including or excluding files
(see the documentation [`/go/build`](/pkg/go/build/)).
Compilation can also be controlled by the name of the file itself by "tagging" the file with
a suffix (before the `.go` or `.s` extension) with an underscore
and the name of the architecture or operating system.
For instance, the file `gopher_arm.go` will only be compiled if the target
processor is an ARM.

Before Go 1.4, a file called just `arm.go` was similarly tagged, but this behavior
can break sources when new architectures are added, causing files to suddenly become tagged.
In 1.4, therefore, a file will be tagged in this manner only if the tag (architecture or operating
system name) is preceded by an underscore.

_Updating_: Packages that depend on the old behavior will no longer compile correctly.
Files with names like `windows.go` or `amd64.go` should either
have explicit build tags added to the source or be renamed to something like
`os_windows.go` or `support_amd64.go`.

### Other changes to the go command

There were a number of minor changes to the
[`cmd/go`](/cmd/go/)
command worth noting.

  - Unless [`cgo`](/cmd/cgo/) is being used to build the package,
    the `go` command now refuses to compile C source files,
    since the relevant C compilers
    ([`6c`](/cmd/6c/) etc.)
    are intended to be removed from the installation in some future release.
    (They are used today only to build part of the runtime.)
    It is difficult to use them correctly in any case, so any extant uses are likely incorrect,
    so we have disabled them.
  - The [`go` `test`](/cmd/go/#hdr-Test_packages)
    subcommand has a new flag, `-o`, to set the name of the resulting binary,
    corresponding to the same flag in other subcommands.
    The non-functional `-file` flag has been removed.
  - The [`go` `test`](/cmd/go/#hdr-Test_packages)
    subcommand will compile and link all `*_test.go` files in the package,
    even when there are no `Test` functions in them.
    It previously ignored such files.
  - The behavior of the
    [`go` `build`](/cmd/go/#hdr-Test_packages)
    subcommand's
    `-a` flag has been changed for non-development installations.
    For installations running a released distribution, the `-a` flag will no longer
    rebuild the standard library and commands, to avoid overwriting the installation's files.

### Changes to package source layout

In the main Go source repository, the source code for the packages was kept in
the directory `src/pkg`, which made sense but differed from
other repositories, including the Go subrepositories.
In Go 1.4, the`  pkg ` level of the source tree is now gone, so for example
the [`fmt`](/pkg/fmt/) package's source, once kept in
directory `src/pkg/fmt`, now lives one level higher in `src/fmt`.

_Updating_: Tools like `godoc` that discover source code
need to know about the new location. All tools and services maintained by the Go team
have been updated.

### SWIG

Due to runtime changes in this release, Go 1.4 requires SWIG 3.0.3.

### Miscellany

The standard repository's top-level `misc` directory used to contain
Go support for editors and IDEs: plugins, initialization scripts and so on.
Maintaining these was becoming time-consuming
and needed external help because many of the editors listed were not used by
members of the core team.
It also required us to make decisions about which plugin was best for a given
editor, even for editors we do not use.

The Go community at large is much better suited to managing this information.
In Go 1.4, therefore, this support has been removed from the repository.
Instead, there is a curated, informative list of what's available on
a [wiki page](/wiki/IDEsAndTextEditorPlugins).

---
Source: The Go project, https://go.dev/doc/go1.4. Licence: BSD 3-Clause, text CC BY 4.0.

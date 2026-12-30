# Introduction to Go 1: Major changes to the library

This section describes significant changes to the core libraries, the ones that
affect the most programs.

### The error type and errors package

The placement of `os.Error` in package `os` is mostly historical: errors first came up when implementing package `os`, and they seemed system-related at the time.
Since then it has become clear that errors are more fundamental than the operating system. For example, it would be nice to use `Errors` in packages that `os` depends on, like `syscall`.
Also, having `Error` in `os` introduces many dependencies on `os` that would otherwise not exist.

Go 1 solves these problems by introducing a built-in `error` interface type and a separate `errors` package (analogous to `bytes` and `strings`) that contains utility functions.
It replaces `os.NewError` with
[`errors.New`](/pkg/errors/#New),
giving errors a more central place in the environment.

So the widely-used `String` method does not cause accidental satisfaction
of the `error` interface, the `error` interface uses instead
the name `Error` for that method:

	    type error interface {
	        Error() string
	    }

The `fmt` library automatically invokes `Error`, as it already
does for `String`, for easy printing of error values.

{{code "/doc/progs/go1.go" `/START ERROR EXAMPLE/` `/END ERROR EXAMPLE/`}}

All standard packages have been updated to use the new interface; the old `os.Error` is gone.

A new package, [`errors`](/pkg/errors/), contains the function

	func New(text string) error

to turn a string into an error. It replaces the old `os.NewError`.

{{code "/doc/progs/go1.go" `/ErrSyntax/`}}

_Updating_:
Running `go` `fix` will update almost all code affected by the change.
Code that defines error types with a `String` method will need to be updated
by hand to rename the methods to `Error`.

### System call errors

The old `syscall` package, which predated `os.Error`
(and just about everything else),
returned errors as `int` values.
In turn, the `os` package forwarded many of these errors, such
as `EINVAL`, but using a different set of errors on each platform.
This behavior was unpleasant and unportable.

In Go 1, the
[`syscall`](/pkg/syscall/)
package instead returns an `error` for system call errors.
On Unix, the implementation is done by a
[`syscall.Errno`](/pkg/syscall/#Errno) type
that satisfies `error` and replaces the old `os.Errno`.

The changes affecting `os.EINVAL` and relatives are
described [elsewhere](#os).

_Updating_:
Running `go` `fix` will update almost all code affected by the change.
Regardless, most code should use the `os` package
rather than `syscall` and so will be unaffected.

### Time

Time is always a challenge to support well in a programming language.
The old Go `time` package had `int64` units, no
real type safety,
and no distinction between absolute times and durations.

One of the most sweeping changes in the Go 1 library is therefore a
complete redesign of the
[`time`](/pkg/time/) package.
Instead of an integer number of nanoseconds as an `int64`,
and a separate `*time.Time` type to deal with human
units such as hours and years,
there are now two fundamental types:
[`time.Time`](/pkg/time/#Time)
(a value, so the `*` is gone), which represents a moment in time;
and [`time.Duration`](/pkg/time/#Duration),
which represents an interval.
Both have nanosecond resolution.
A `Time` can represent any time into the ancient
past and remote future, while a `Duration` can
span plus or minus only about 290 years.
There are methods on these types, plus a number of helpful
predefined constant durations such as `time.Second`.

Among the new methods are things like
[`Time.Add`](/pkg/time/#Time.Add),
which adds a `Duration` to a `Time`, and
[`Time.Sub`](/pkg/time/#Time.Sub),
which subtracts two `Times` to yield a `Duration`.

The most important semantic change is that the Unix epoch (Jan 1, 1970) is now
relevant only for those functions and methods that mention Unix:
[`time.Unix`](/pkg/time/#Unix)
and the [`Unix`](/pkg/time/#Time.Unix)
and [`UnixNano`](/pkg/time/#Time.UnixNano) methods
of the `Time` type.
In particular,
[`time.Now`](/pkg/time/#Now)
returns a `time.Time` value rather than, in the old
API, an integer nanosecond count since the Unix epoch.

{{code "/doc/progs/go1.go" `/sleepUntil/` `/^}/`}}

The new types, methods, and constants have been propagated through
all the standard packages that use time, such as `os` and
its representation of file time stamps.

_Updating_:
The `go` `fix` tool will update many uses of the old `time` package to use the new
types and methods, although it does not replace values such as `1e9`
representing nanoseconds per second.
Also, because of type changes in some of the values that arise,
some of the expressions rewritten by the fix tool may require
further hand editing; in such cases the rewrite will include
the correct function or method for the old functionality, but
may have the wrong type or require further analysis.

---
Source: The Go project, https://go.dev/doc/go1. Licence: BSD 3-Clause, text CC BY 4.0.

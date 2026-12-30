# Introduction to Go 1: Changes to the language

### Append

The `append` predeclared variadic function makes it easy to grow a slice
by adding elements to the end.
A common use is to add bytes to the end of a byte slice when generating output.
However, `append` did not provide a way to append a string to a `[]byte`,
which is another common case.

{{code "/doc/progs/go1.go" `/greeting := ..byte/` `/append.*hello/`}}

By analogy with the similar property of `copy`, Go 1
permits a string to be appended (byte-wise) directly to a byte
slice, reducing the friction between strings and byte slices.
The conversion is no longer necessary:

{{code "/doc/progs/go1.go" `/append.*world/`}}

_Updating_:
This is a new feature, so existing code needs no changes.

### Close

The `close` predeclared function provides a mechanism
for a sender to signal that no more values will be sent.
It is important to the implementation of `for` `range`
loops over channels and is helpful in other situations.
Partly by design and partly because of race conditions that can occur otherwise,
it is intended for use only by the goroutine sending on the channel,
not by the goroutine receiving data.
However, before Go 1 there was no compile-time checking that `close`
was being used correctly.

To close this gap, at least in part, Go 1 disallows `close` on receive-only channels.
Attempting to close such a channel is a compile-time error.

{{code "/doc/progs/go1.go" `/STARTCLOSE/` `/ENDCLOSE/`}}

_Updating_:
Existing code that attempts to close a receive-only channel was
erroneous even before Go 1 and should be fixed. The compiler will
now reject such code.

### Composite literals

In Go 1, a composite literal of array, slice, or map type can elide the
type specification for the elements' initializers if they are of pointer type.
All four of the initializations in this example are legal; the last one was illegal before Go 1.

{{code "/doc/progs/go1.go" `/type Date struct/` `/STOP/`}}

_Updating_:
This change has no effect on existing code, but the command
`gofmt` `-s` applied to existing source
will, among other things, elide explicit element types wherever permitted.

### Goroutines during init

The old language defined that `go` statements executed during initialization created goroutines but that they did not begin to run until initialization of the entire program was complete.
This introduced clumsiness in many places and, in effect, limited the utility
of the `init` construct:
if it was possible for another package to use the library during initialization, the library
was forced to avoid goroutines.
This design was done for reasons of simplicity and safety but,
as our confidence in the language grew, it seemed unnecessary.
Running goroutines during initialization is no more complex or unsafe than running them during normal execution.

In Go 1, code that uses goroutines can be called from
`init` routines and global initialization expressions
without introducing a deadlock.

{{code "/doc/progs/go1.go" `/PackageGlobal/` `/^}/`}}

_Updating_:
This is a new feature, so existing code needs no changes,
although it's possible that code that depends on goroutines not starting before `main` will break.
There was no such code in the standard repository.

### The rune type

The language spec allows the `int` type to be 32 or 64 bits wide, but current implementations set `int` to 32 bits even on 64-bit platforms.
It would be preferable to have `int` be 64 bits on 64-bit platforms.
(There are important consequences for indexing large slices.)
However, this change would waste space when processing Unicode characters with
the old language because the `int` type was also used to hold Unicode code points: each code point would waste an extra 32 bits of storage if `int` grew from 32 bits to 64.

To make changing to 64-bit `int` feasible,
Go 1 introduces a new basic type, `rune`, to represent
individual Unicode code points.
It is an alias for `int32`, analogous to `byte`
as an alias for `uint8`.

Character literals such as `'a'`, `'語'`, and `'\u0345'`
now have default type `rune`,
analogous to `1.0` having default type `float64`.
A variable initialized to a character constant will therefore
have type `rune` unless otherwise specified.

Libraries have been updated to use `rune` rather than `int`
when appropriate. For instance, the functions `unicode.ToLower` and
relatives now take and return a `rune`.

{{code "/doc/progs/go1.go" `/STARTRUNE/` `/ENDRUNE/`}}

_Updating_:
Most source code will be unaffected by this because the type inference from
`:=` initializers introduces the new type silently, and it propagates
from there.
Some code may get type errors that a trivial conversion will resolve.

### The error type

Go 1 introduces a new built-in type, `error`, which has the following definition:

	    type error interface {
	        Error() string
	    }

Since the consequences of this type are all in the package library,
it is discussed [below](#errors).

### Deleting from maps

In the old language, to delete the entry with key `k` from map `m`, one wrote the statement,

	    m[k] = value, false

This syntax was a peculiar special case, the only two-to-one assignment.
It required passing a value (usually ignored) that is evaluated but discarded,
plus a boolean that was nearly always the constant `false`.
It did the job but was odd and a point of contention.

In Go 1, that syntax has gone; instead there is a new built-in
function, `delete`. The call

{{code "/doc/progs/go1.go" `/delete\(m, k\)/`}}

will delete the map entry retrieved by the expression `m[k]`.
There is no return value. Deleting a non-existent entry is a no-op.

_Updating_:
Running `go` `fix` will convert expressions of the form `m[k] = value,
false` into `delete(m, k)` when it is clear that
the ignored value can be safely discarded from the program and
`false` refers to the predefined boolean constant.
The fix tool
will flag other uses of the syntax for inspection by the programmer.

### Iterating in maps

The old language specification did not define the order of iteration for maps,
and in practice it differed across hardware platforms.
This caused tests that iterated over maps to be fragile and non-portable, with the
unpleasant property that a test might always pass on one machine but break on another.

In Go 1, the order in which elements are visited when iterating
over a map using a `for` `range` statement
is defined to be unpredictable, even if the same loop is run multiple
times with the same map.
Code should not assume that the elements are visited in any particular order.

This change means that code that depends on iteration order is very likely to break early and be fixed long before it becomes a problem.
Just as important, it allows the map implementation to ensure better map balancing even when programs are using range loops to select an element from a mapl.

{{code "/doc/progs/go1.go" `/Sunday/` `/^	}/`}}

_Updating_:
This is one change where tools cannot help. Most existing code
will be unaffected, but some programs may break or misbehave; we
recommend manual checking of all range statements over maps to
verify they do not depend on iteration order. There were a few such
examples in the standard repository; they have been fixed.
Note that it was already incorrect to depend on the iteration order, which
was unspecified. This change codifies the unpredictability.

### Multiple assignment

The language specification has long guaranteed that in assignments
the right-hand-side expressions are all evaluated before any left-hand-side expressions are assigned.
To guarantee predictable behavior,
Go 1 refines the specification further.

If the left-hand side of the assignment
statement contains expressions that require evaluation, such as
function calls or array indexing operations, these will all be done
using the usual left-to-right rule before any variables are assigned
their value. Once everything is evaluated, the actual assignments
proceed in left-to-right order.

These examples illustrate the behavior.

{{code "/doc/progs/go1.go" `/sa :=/` `/then sc.0. = 2/`}}

_Updating_:
This is one change where tools cannot help, but breakage is unlikely.
No code in the standard repository was broken by this change, and code
that depended on the previous unspecified behavior was already incorrect.

### Returns and shadowed variables

A common mistake is to use `return` (without arguments) after an assignment to a variable that has the same name as a result variable but is not the same variable.
This situation is called _shadowing_: the result variable has been shadowed by another variable with the same name declared in an inner scope.

In functions with named return values,
the Go 1 compilers disallow return statements without arguments if any of the named return values is shadowed at the point of the return statement.
(It isn't part of the specification, because this is one area we are still exploring;
the situation is analogous to the compilers rejecting functions that do not end with an explicit return statement.)

This function implicitly returns a shadowed return value and will be rejected by the compiler:

{{code "/doc/progs/go1.go" `/^func Bug/` `/^}$/`}}

_Updating_:
Code that shadows return values in this way will be rejected by the compiler and will need to be fixed by hand.
The few cases that arose in the standard repository were mostly bugs.

### Copying structs with unexported fields

The old language did not allow a package to make a copy of a struct value containing unexported fields belonging to a different package.
There was, however, a required exception for a method receiver;
also, the implementations of `copy` and `append` have never honored the restriction.

Go 1 will allow packages to copy struct values containing unexported fields from other packages.
Besides resolving the inconsistency,
this change admits a new kind of API: a package can return an opaque value without resorting to a pointer or interface.
The new implementations of `time.Time` and
`reflect.Value` are examples of types taking advantage of this new property.

As an example, if package `p` includes the definitions,

	    type Struct struct {
	        Public int
	        secret int
	    }
	    func NewStruct(a int) Struct {  // Note: not a pointer.
	        return Struct{a, f(a)}
	    }
	    func (s Struct) String() string {
	        return fmt.Sprintf("{%d (secret %d)}", s.Public, s.secret)
	    }

a package that imports `p` can assign and copy values of type
`p.Struct` at will.
Behind the scenes the unexported fields will be assigned and copied just
as if they were exported,
but the client code will never be aware of them. The code

	    import "p"

	    myStruct := p.NewStruct(23)
	    copyOfMyStruct := myStruct
	    fmt.Println(myStruct, copyOfMyStruct)

will show that the secret field of the struct has been copied to the new value.

_Updating_:
This is a new feature, so existing code needs no changes.

### Equality

Before Go 1, the language did not define equality on struct and array values.
This meant,
among other things, that structs and arrays could not be used as map keys.
On the other hand, Go did define equality on function and map values.
Function equality was problematic in the presence of closures
(when are two closures equal?)
while map equality compared pointers, not the maps' content, which was usually
not what the user would want.

Go 1 addressed these issues.
First, structs and arrays can be compared for equality and inequality
(`==` and `!=`),
and therefore be used as map keys,
provided they are composed from elements for which equality is also defined,
using element-wise comparison.

{{code "/doc/progs/go1.go" `/type Day struct/` `/Printf/`}}

Second, Go 1 removes the definition of equality for function values,
except for comparison with `nil`.
Finally, map equality is gone too, also except for comparison with `nil`.

Note that equality is still undefined for slices, for which the
calculation is in general infeasible. Also note that the ordered
comparison operators (< <=
`>` `>=`) are still undefined for
structs and arrays.

_Updating_:
Struct and array equality is a new feature, so existing code needs no changes.
Existing code that depends on function or map equality will be
rejected by the compiler and will need to be fixed by hand.
Few programs will be affected, but the fix may require some
redesign.

---
Source: The Go project, https://go.dev/doc/go1. Licence: BSD 3-Clause, text CC BY 4.0.

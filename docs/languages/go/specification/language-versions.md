# Language versions

The Go 1 compatibility guarantee ensures that
programs written to the Go 1 specification will continue to compile and run
correctly, unchanged, over the lifetime of that specification.
More generally, as adjustments are made and features added to the language,
the compatibility guarantee ensures that a Go program that works with a
specific Go language version will continue to work with any subsequent version.

For instance, the ability to use the prefix `0b` for binary
integer literals was introduced with Go 1.13, indicated
by [Go 1.13] in the section on
integer literals.
Source code containing an integer literal such as `0b1011`
will be rejected if the implied or required language version used by
the compiler is older than Go 1.13.

The following table describes the minimum language version required for
features introduced after Go 1.

#### Go 1.9

- An alias declaration may be used to declare an alias name for a type.

#### Go 1.13

- Integer literals may use the prefixes `0b`, `0B`, `0o`,
and `0O` for binary, and octal literals, respectively.

- Hexadecimal floating-point literals may be written using the prefixes
`0x` and `0X`.

- The imaginary suffix `i` may be used with any (binary, decimal, hexadecimal)
integer or floating-point literal, not just decimal literals.

- The digits of any number literal may be separated (grouped)
using underscores `_`.

- The shift count in a shift operation may be a signed integer type.

#### Go 1.14

- Embedding a method more than once through different embedded interfaces
is not an error.

#### Go 1.17

- A slice may be converted to an array pointer if the slice and array element
types match, and the array is not longer than the slice.

- The built-in package `unsafe` includes the new functions
`Add` and `Slice`.

#### Go 1.18

The 1.18 release adds polymorphic functions and types ("generics") to the language.
Specifically:

- The set of operators and punctuation includes the new token `~`.

- Function and type declarations may declare type parameters.

- Interface types may embed arbitrary types (not just type names of interfaces)
as well as union and `~T` type elements.

- The set of predeclared types includes the new types
`any` and `comparable`.

#### Go 1.20

- A slice may be converted to an array if the slice and array element
types match and the array is not longer than the slice.

- The built-in package `unsafe` includes the new functions
`SliceData`, `String`, and `StringData`.

- Comparable types (such as ordinary interfaces) may satisfy
`comparable` constraints, even if the type arguments are not strictly comparable.

#### Go 1.21

- The set of predeclared functions includes the new functions
`min`, `max`, and `clear`.

- Type inference uses the types of interface methods for inference.
It also infers type arguments for generic functions assigned to variables or
passed as arguments to other (possibly generic) functions.

#### Go 1.22

- In a "for" statement, each iteration has its own set of iteration
variables rather than sharing the same variables in each iteration.

- A "for" statement with "range" clause may iterate over
integer values from zero to an upper limit.

#### Go 1.23

- A "for" statement with "range" clause accepts an iterator
function as range expression.

#### Go 1.24

- An alias declaration may declare
type parameters.

#### Go 1.26

- The predeclared function `new` may also be used
with an expression (rather than a type) argument.

#### Go 1.27

- A method declaration may declare
type parameters.

- A key in a struct composite literal may
be any valid field selector for the struct type,
not just a (top-level) field name of the struct.

#### Go 1.28

- The type of a composite literal may be omitted
if the type can be inferred from assignment context.
The requirement that the composite literal be an element or a map key within a
composite literal of array, slice, or map type has been removed.

- An integer value may be converted
to a string type only if the value's underlying type is `byte` or `rune`,
or if it is an untyped rune constant.
The ability to convert any integer value to a string type has been removed.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.

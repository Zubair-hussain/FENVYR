# Introduction to Go 1.20: Changes to the language

Go 1.20 includes four changes to the language.

Go 1.17 added [conversions from slice to an array pointer](/ref/spec#Conversions_from_slice_to_array_or_array_pointer).
Go 1.20 extends this to allow conversions from a slice to an array:
given a slice `x`, `[4]byte(x)` can now be written
instead of `*(*[4]byte)(x)`.

The [`unsafe` package](/ref/spec/#Package_unsafe) defines
three new functions `SliceData`, `String`, and `StringData`.
Along with Go 1.17's `Slice`, these functions now provide the complete ability to
construct and deconstruct slice and string values, without depending on their exact representation.

The specification now defines that struct values are compared one field at a time,
considering fields in the order they appear in the struct type definition,
and stopping at the first mismatch.
The specification could previously have been read as if
all fields needed to be compared beyond the first mismatch.
Similarly, the specification now defines that array values are compared
one element at a time, in increasing index order.
In both cases, the difference affects whether certain comparisons must panic.
Existing programs are unchanged: the new spec wording describes
what the implementations have always done.

[Comparable types](/ref/spec#Comparison_operators) (such as ordinary interfaces)
may now satisfy `comparable` constraints, even if the type arguments
are not strictly comparable (comparison may panic at runtime).
This makes it possible to instantiate a type parameter constrained by `comparable`
(e.g., a type parameter for a user-defined generic map key) with a non-strictly comparable type argument
such as an interface type, or a composite type containing an interface type.

---
Source: The Go project, https://go.dev/doc/go1.20. Licence: BSD 3-Clause, text CC BY 4.0.

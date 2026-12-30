# Method sets

The method set of a type determines the methods that can be
called on an operand of that type.
Every type has a (possibly empty) method set associated with it:

- The method set of a defined type `T` consists of all
methods declared with receiver type `T`.

- The method set of a pointer to a defined type `T`
(where `T` is neither a pointer nor an interface)
is the set of all methods declared with receiver `*T` or `T`.

- The method set of an interface type is the intersection
of the method sets of each type in the interface's type set
(the resulting method set is usually just the set of declared methods in the interface).

Further rules apply to structs (and pointer to structs) containing embedded fields,
as described in the section on struct types.
Any other type has an empty method set.

In a method set, each method must have a
unique
non-blank method name.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.

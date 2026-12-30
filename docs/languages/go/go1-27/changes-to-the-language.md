# Introduction to Go 1.27: Changes to the language

Go 1.27 now supports [generic methods](/issue/77273):
a [method declaration](/ref/spec#Method_declarations) may declare its own
[type parameters](/ref/spec#Type_parameter_declarations).
This widely anticipated change allows adding generic functions within
the namespace of a particular data type where before one had to declare
such functions with a scope of the entire package.
As an example, `math/rand/v2` now also declares a generic method with signature
`(*Rand) N[Int intType](Int) Int`, whereas previously it had just a
generic function `N[Int intType](Int) Int` (see [below](#rand) for details).
Note that methods of [interfaces](/ref/spec#Interface_types) may not declare
type parameters nor can interface methods be implemented by generic methods.

A key in a [struct literal](/ref/spec#Composite_literals) may now be any
valid [field selector](/issue/9859) for the struct type, not just a
(top-level) field name of the struct.

Function type inference has been [generalized](/issue/77245) to apply in all
contexts where a generic function is [assigned](/ref/spec#Assignability) to a
variable of (or converted to) a matching function type.

---
Source: The Go project, https://go.dev/doc/go1.27. Licence: BSD 3-Clause, text CC BY 4.0.

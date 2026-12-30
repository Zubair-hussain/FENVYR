# Types

A type determines a set of values together with operations and methods specific
to those values. A type may be denoted by a type name, if it has one, which must be
followed by type arguments if the type is generic.
A type may also be specified using a type literal, which composes a type
from existing types.

```go
Type     = TypeName [ TypeArgs ] | TypeLit | "(" Type ")" .
TypeName = identifier | QualifiedIdent .
TypeArgs = "[" TypeList [ "," ] "]" .
TypeList = Type { "," Type } .
TypeLit  = ArrayType | StructType | PointerType | FunctionType | InterfaceType |
           SliceType | MapType | ChannelType .
```

The language predeclares certain type names.
Others are introduced with type declarations
or type parameter lists.
Composite types—array, struct, pointer, function,
interface, slice, map, and channel types—may be constructed using
type literals.

Predeclared types (excluding `any`),
defined types, and
type parameters are called named types.
An alias denotes a named type if the type given in the alias declaration is a named type.
All named types are distinct.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.

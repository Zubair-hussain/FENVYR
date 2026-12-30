# Precompiled Header and Modules Internals: AST Reader Integration Points

The "lazy" deserialization behavior of AST files requires their integration
into several completely different submodules of Clang. For example, lazily
deserializing the declarations during name lookup requires that the name-lookup
routines be able to query the AST file to find entities stored there.

For each Clang data structure that requires direct interaction with the AST
reader logic, there is an abstract class that provides the interface between
the two modules. The `ASTReader` class, which handles the loading of an AST
file, inherits from all of these abstract classes to provide lazy
deserialization of Clang's data structures. `ASTReader` implements the
following abstract classes:

`ExternalSLocEntrySource`

: This abstract interface is associated with the `SourceManager` class, and
  is used whenever the `source manager` needs to
  load the details of a file, buffer, or macro instantiation.

`IdentifierInfoLookup`

: This abstract interface is associated with the `IdentifierTable` class, and
  is used whenever the program source refers to an identifier that has not yet
  been seen. In this case, the AST reader searches for this identifier within
  its `identifier table` to load any top-level
  declarations or macros associated with that identifier.

`ExternalASTSource`

: This abstract interface is associated with the `ASTContext` class, and is
  used whenever the abstract syntax tree nodes need to loaded from the AST
  file. It provides the ability to de-serialize declarations and types
  identified by their numeric values, read the bodies of functions when
  required, and read the declarations stored within a declaration context
  (either for iteration or for name lookup).

`ExternalSemaSource`

: This abstract interface is associated with the `Sema` class, and is used
  whenever semantic analysis needs to read information from the `global
  method pool`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/PCHInternals.html. Licence: Apache-2.0 with LLVM exceptions.

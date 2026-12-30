# readability-identifier-naming: The default mapping table of Hungarian Notation

In Hungarian notation, a variable name starts with a group of lower-case
letters which are mnemonics for the type or purpose of that variable, followed
by whatever name the programmer has chosen; this last part is sometimes
distinguished as the given name. The first character of the given name can be
capitalized to separate it from the type indicators (see also CamelCase).
Otherwise the case of this character denotes scope.

The following table maps type names to their default Hungarian notation
prefixes. You can define custom mappings in the configuration file.

**There are more trivial options for Hungarian Notation:**

- **HungarianNotation.General.\***: Options not belonging to any specific
  declaration.
- **HungarianNotation.CString.\***: Options for null-terminated strings.
- **HungarianNotation.DerivedType.\***: Options for derived types.
- **HungarianNotation.PrimitiveType.\***: Options for primitive types.
- **HungarianNotation.UserDefinedType.\***: Options for user-defined types.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/identifier-naming.html. Licence: Apache-2.0 with LLVM exceptions.

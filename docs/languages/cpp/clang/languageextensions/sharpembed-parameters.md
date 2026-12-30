# Clang Language Extensions: #embed Parameters

### `clang::offset`

The `clang::offset` embed parameter may appear zero or one time in the
embed parameter sequence. Its preprocessor argument clause shall be present and
have the form:

```text
( constant-expression )
```

and shall be an integer constant expression. The integer constant expression
shall not evaluate to a value less than 0. The token `defined` shall not
appear within the constant expression.

The offset will be used when reading the contents of the embedded resource to
specify the starting offset to begin embedding from. The resources is treated
as being empty if the specified offset is larger than the number of bytes in
the resource. The offset will be applied *before* any `limit` parameters are
applied.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

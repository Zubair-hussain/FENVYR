# ast --- Abstract syntax trees: Compiler flags

The following flags may be passed to `compile` in order to change
effects on the compilation of a program:

**`PyCF_ALLOW_TOP_LEVEL_AWAIT`**

   Enables support for top-level `await`, `async for`, `async with`
   and async comprehensions.

   New in version 3.8

**`PyCF_ONLY_AST`**

   Generates and returns an abstract syntax tree instead of returning a
   compiled code object.

**`PyCF_OPTIMIZED_AST`**

   The returned AST is optimized according to the *optimize* argument
   in `compile` or `ast.parse`.

   New in version 3.13

**`PyCF_TYPE_COMMENTS`**

   Enables support for `484` and `526` style type comments
   (`# type: <type>`, `# type: ignore <stuff>`).

   New in version 3.8

---
Source: Python documentation, https://docs.python.org/3/library/ast.html. Licence: PSF License 2, examples 0BSD.

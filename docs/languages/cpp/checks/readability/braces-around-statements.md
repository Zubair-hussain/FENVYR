# readability-braces-around-statements

`google-readability-braces-around-statements` redirects here as an alias for
this check.

Checks that bodies of `if` statements and loops (`for`, `do while`, and
`while`) are inside braces.

Before:

```c++
if (condition)
  statement;
```

After:

```c++
if (condition) {
  statement;
}
```

## Options

**`ShortStatementLines`**

Defines the minimal number of lines that the statement should have in order
to trigger this check.

The number of lines is counted from the end of condition or initial keyword
(`do`/`else`) until the last line of the inner statement. A value of `0` means
that braces will be added to all statements that do not already have them.
Default is `0`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/braces-around-statements.html. Licence: Apache-2.0 with LLVM exceptions.

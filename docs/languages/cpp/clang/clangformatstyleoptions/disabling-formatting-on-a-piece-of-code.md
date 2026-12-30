# ClangFormatStyleOptions: Disabling Formatting on a Piece of Code

Clang-format understands also special comments that switch formatting in a
delimited range. The code between a comment `// clang-format off` or
`/* clang-format off */` up to a comment `// clang-format on` or
`/* clang-format on */` will not be formatted. The comments themselves will be
formatted (aligned) normally. Also, a colon (`:`) and additional text may
follow `// clang-format off` or `// clang-format on` to explain why
clang-format is turned off or back on.

```c++
int formatted_code;
// clang-format off
    void    unformatted_code  ;
// clang-format on
void formatted_code_again;
```

In addition, the `OneLineFormatOffRegex` option gives you a concise way to
disable formatting for all of the lines that match the regular expression.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangFormatStyleOptions.html. Licence: Apache-2.0 with LLVM exceptions.

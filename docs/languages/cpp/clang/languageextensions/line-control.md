# Clang Language Extensions: Line Control

Clang supports an extension for source line control, which takes the
form of a preprocessor directive starting with an unsigned integral
constant. In addition to the standard `#line` directive, this form
allows control of an include stack and header file type, which is used
in issuing diagnostics. These lines are emitted in preprocessed
output.

```c
# <line:number> <filename:string> <header-type:numbers>
```

The filename is optional, and if unspecified indicates no change in
source filename. The header-type is an optional, whitespace-delimited,
sequence of magic numbers as follows.

- `1:` Push the current source file name onto the include stack and
  enter a new file.
- `2`: Pop the include stack and return to the specified file. If
  the filename is `""`, the name popped from the include stack is
  used. Otherwise there is no requirement that the specified filename
  matches the current source when originally pushed.
- `3`: Enter a system-header region. System headers often contain
  implementation-specific source that would normally emit a diagnostic.
- `4`: Enter an implicit `extern "C"` region. This is not required on
  modern systems where system headers are C++-aware.

At most a single `1` or `2` can be present, and values must be in
ascending order.

Examples are:

```c
# 57 // Advance (or return) to line 57 of the current source file
# 57 "frob" // Set to line 57 of "frob"
# 1 "foo.h" 1 // Enter "foo.h" at line 1
# 59 "main.c" 2 // Leave current include and return to "main.c"
# 1 "/usr/include/stdio.h" 1 3 // Enter a system header
# 60 "" 2 // return to "main.c"
# 1 "/usr/ancient/header.h" 1 4 // Enter an implicit extern "C" header
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

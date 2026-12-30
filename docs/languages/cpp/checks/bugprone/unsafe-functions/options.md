# bugprone-unsafe-functions: Options

**`ReportMoreUnsafeFunctions`**

When `true`, additional functions from widely used APIs (such as POSIX) are
added to the list of reported functions.
See the main documentation of the check for the complete list as to what
this option enables.
Default is `true`.

**`ReportDefaultFunctions`**

When `true`, the check reports the default set of functions.
Consider changing the setting to false if you only want to see custom
functions matched via `custom functions`.
Default is `true`.

**`CustomFunctions`**

A semicolon-separated list of custom functions to be matched. A matched
function contains a regular expression, an optional name of the replacement
function, and an optional reason, separated by comma. For more information,
see `Custom functions`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/unsafe-functions.html. Licence: Apache-2.0 with LLVM exceptions.

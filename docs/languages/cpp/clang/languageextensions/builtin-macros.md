# Clang Language Extensions: Builtin Macros

`__BASE_FILE__`
: Defined to a string that contains the name of the main input file passed to
  Clang.

`__FILE_NAME__`
: Clang-specific extension that functions similar to `__FILE__` but only
  renders the last path component (the filename) instead of an
  invocation-dependent full path to that file.

`__COUNTER__`
: Defined to an integer value that starts at zero and is incremented each time
  the `__COUNTER__` macro is expanded. This is a standard feature in C2y but
  is an extension in earlier language modes and in C++. This macro can only be
  expanded 2147483647 times at most.

`__INCLUDE_LEVEL__`
: Defined to an integral value that is the include depth of the file currently
  being translated. For the main file, this value is zero.

`__TIMESTAMP__`
: Defined to the date and time of the last modification of the current source
  file.

`__clang__`
: Defined when compiling with Clang.

`__clang_major__`
: Defined to the major marketing version number of Clang (e.g., the 2 in
  2.0.1). Note that marketing version numbers should not be used to check for
  language features, as different vendors use different numbering schemes.
  Instead, use the `langext-feature-check`.

`__clang_minor__`
: Defined to the minor version number of Clang (e.g., the 0 in 2.0.1). Note
  that marketing version numbers should not be used to check for language
  features, as different vendors use different numbering schemes. Instead, use
  the `langext-feature-check`.

`__clang_patchlevel__`
: Defined to the marketing patch level of Clang (e.g., the 1 in 2.0.1).

`__clang_version__`
: Defined to a string that captures the Clang marketing version, including the
  Subversion tag or revision number, e.g., "`1.5 (trunk 102332)`".

`__clang_literal_encoding__`
: Defined to a narrow string literal that represents the current encoding of
  narrow string literals, e.g., `"hello"`. This macro typically expands to
  "UTF-8" (but may change in the future if the
  `-fexec-charset="Encoding-Name"` option is implemented.)

`__clang_wide_literal_encoding__`
: Defined to a narrow string literal that represents the current encoding of
  wide string literals, e.g., `L"hello"`. This macro typically expands to
  "UTF-16" or "UTF-32" (but may change in the future if the
  `-fwide-exec-charset="Encoding-Name"` option is implemented.)

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

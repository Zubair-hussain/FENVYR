# bugprone-raw-memory-call-on-non-trivial-type

Flags use of the C standard library functions `memset`, `memcpy` and
`memcmp` and similar derivatives on non-trivial types.

The check will detect the following functions: `memset`, `std::memset`,
`std::memcpy`, `memcpy`, `std::memmove`, `memmove`, `std::strcpy`,
`strcpy`, `memccpy`, `stpncpy`, `strncpy`, `std::memcmp`, `memcmp`,
`std::strcmp`, `strcmp`, `strncmp`.

## Options

**`MemSetNames`**

Specify extra functions to flag that act similarly to `memset`. Specify
names in a semicolon-delimited list. Default is an empty string.

**`MemCpyNames`**

Specify extra functions to flag that act similarly to `memcpy`. Specify
names in a semicolon-delimited list. Default is an empty string.

**`MemCmpNames`**

Specify extra functions to flag that act similarly to `memcmp`. Specify
names in a semicolon-delimited list. Default is an empty string.

This check corresponds to the CERT C++ Coding Standard rule
[OOP57-CPP. Prefer special member functions and overloaded operators to C
Standard Library functions](https://cmu-sei.github.io/secure-coding-standards/sei-cert-cpp-coding-standard/rules/object-oriented-programming-oop/oop57-cpp/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/raw-memory-call-on-non-trivial-type.html. Licence: Apache-2.0 with LLVM exceptions.

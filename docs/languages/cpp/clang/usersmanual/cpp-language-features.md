# Clang Compiler User's Manual: C++ Language Features

clang fully implements all of standard C++98 except for exported
templates (which were removed in C++11), all of standard C++11,
C++14, and C++17, and most of C++20 and C++23.

See the [C++ support in Clang](https://clang.llvm.org/cxx_status.html) page
for detailed information on C++ feature support across Clang versions.

### Controlling implementation limits

**`-fbracket-depth=N`**

Sets the limit for nested parentheses, brackets, and braces to N.  The
default is 256.

**`-fconstexpr-depth=N`**

Sets the limit for constexpr function invocations to N. The default is 512.

**`-fconstexpr-steps=N`**

Sets the limit for the number of full-expressions evaluated in a single
constant expression evaluation. This also controls the maximum size
of array and dynamic array allocation that can be constant evaluated.
The default is 1048576, and the limit can be disabled with `-fconstexpr-steps=0`.

**`-ftemplate-depth=N`**

Sets the limit for recursively nested template instantiations to N.  The
default is 1024.

**`-foperator-arrow-depth=N`**

Sets the limit for iterative calls to 'operator->' functions to N.  The
default is 256.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.

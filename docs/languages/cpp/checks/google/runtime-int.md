# google-runtime-int

Finds uses of `short`, `long` and `long long` and suggest replacing them
with `u?intXX(_t)?`.

The corresponding style guide rule:
<https://google.github.io/styleguide/cppguide.html#Integer_Types>.

Corresponding cpplint.py check: `runtime/int`.

## Options

**`UnsignedTypePrefix`**

A string specifying the unsigned type prefix. Default is `uint`.

**`SignedTypePrefix`**

A string specifying the signed type prefix. Default is `int`.

**`TypeSuffix`**

A string specifying the type suffix. Default is an empty string.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/google/runtime-int.html. Licence: Apache-2.0 with LLVM exceptions.

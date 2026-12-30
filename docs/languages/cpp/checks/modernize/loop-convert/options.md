# modernize-loop-convert: Options

**`UseCxx20ReverseRanges`**

When set to true convert loops when in C++20 or later mode using
`std::views::reverse`.
Default is `true`.

**`MakeReverseRangeFunction`**

Specify the function used to reverse an iterator pair, the function should
accept a class with `rbegin` and `rend` methods and return a
class with `begin` and `end` methods that call the `rbegin` and
`rend` methods respectively. Common examples are `std::views::reverse`
and `llvm::reverse`.
Default is an empty string.

**`MakeReverseRangeHeader`**

Specifies the header file where `MakeReverseRangeFunction` is
declared. For the previous examples this option would be set to
`range/v3/view/reverse.hpp` and `llvm/ADT/STLExtras.h` respectively.
If this is an empty string and `MakeReverseRangeFunction` is set,
the check will proceed on the assumption that the function is already
available in the translation unit.
This can be wrapped in angle brackets to signify to add the include as a
system include.
Default is an empty string.

**`IncludeStyle`**

A string specifying which include-style is used, `llvm` or `google`. Default is `llvm`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/loop-convert.html. Licence: Apache-2.0 with LLVM exceptions.

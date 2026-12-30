# cppcoreguidelines-use-enum-class

Finds unscoped (non-class) `enum` declarations and suggests using
`enum class` instead. Unnamed `enum`s are ignored and will be handled by check implementing [Enum.6](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#enum6-avoid-unnamed-enumerations).

This check implements [Enum.3](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#renum-class)
from the C++ Core Guidelines.

Example:

```c++
enum E {};        // use "enum class E {};" instead
enum class E {};  // OK

struct S {
    enum E {};    // use "enum class E {};" instead
                  // OK with option IgnoreUnscopedEnumsInClasses
};

namespace N {
    enum E {};    // use "enum class E {};" instead
}
```

## Options

**`IgnoreUnscopedEnumsInClasses`**

When `true`, ignores unscoped `enum` declarations in classes.
Default is `false`.

**`IgnoreMacros`**

When `true`, ignores unscoped `enum` declarations within macros.
Default is `false`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/use-enum-class.html. Licence: Apache-2.0 with LLVM exceptions.

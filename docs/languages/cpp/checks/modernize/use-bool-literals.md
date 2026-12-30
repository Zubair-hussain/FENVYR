# modernize-use-bool-literals

Finds integer literals which are cast to `bool`.

```cpp
bool p = 1;
bool f = static_cast<bool>(1);
std::ios_base::sync_with_stdio(0);
bool x = p ? 1 : 0;

// transforms to

bool p = true;
bool f = true;
std::ios_base::sync_with_stdio(false);
bool x = p ? true : false;
```

## Options

**`IgnoreMacros`**

If set to `true`, the check will not give warnings inside macros. Default
is `true`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-bool-literals.html. Licence: Apache-2.0 with LLVM exceptions.

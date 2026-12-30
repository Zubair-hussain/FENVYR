# readability-redundant-smartptr-get

Find and remove redundant calls to smart pointer's `.get()` method.

Examples:

```cpp
ptr.get()->Foo()  ==>  ptr->Foo()
*ptr.get()  ==>  *ptr
*ptr->get()  ==>  **ptr
if (ptr.get() == nullptr) ... => if (ptr == nullptr) ...
```

## Options

**`IgnoreMacros`**

If this option is set to `true` (default is `true`), the check will not warn
about calls inside macros.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/redundant-smartptr-get.html. Licence: Apache-2.0 with LLVM exceptions.

# abseil-str-cat-append

Flags uses of `absl::StrCat()` to append to a `std::string`. Suggests
`absl::StrAppend()` should be used instead.

The extra calls cause unnecessary temporary strings to be constructed. Removing
them makes the code smaller and faster.

```cpp
a = absl::StrCat(a, b); // Use absl::StrAppend(&a, b) instead.
```

Does not diagnose cases where `absl::StrCat()` is used as a template
argument for a functor.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/str-cat-append.html. Licence: Apache-2.0 with LLVM exceptions.

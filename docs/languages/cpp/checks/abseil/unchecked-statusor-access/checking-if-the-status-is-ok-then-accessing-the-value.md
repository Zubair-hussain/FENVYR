# abseil-unchecked-statusor-access: Checking if the status is ok, then accessing the value

The check recognizes all straightforward ways for checking the status
and accessing the value contained in a `StatusOr<T>` object. For
example:

```cpp
void f(absl::StatusOr<int> x) {
  if (x.ok()) {
    use(*x);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

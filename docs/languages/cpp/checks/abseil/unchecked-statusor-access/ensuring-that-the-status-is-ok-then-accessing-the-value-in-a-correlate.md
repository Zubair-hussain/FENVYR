# abseil-unchecked-statusor-access: Ensuring that the status is ok, then accessing the value in a correlated branch

The check is aware of correlated branches in the code and can figure out
when a `StatusOr<T>` object is ensured to have ok status on all
execution paths that lead to an access. For example:

```cpp
void f(absl::StatusOr<int> x) {
  bool safe = false;
  if (x.ok() && SomeOtherCondition()) {
    safe = true;
  }
  // ... more code...
  if (safe) {
    use(*x);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

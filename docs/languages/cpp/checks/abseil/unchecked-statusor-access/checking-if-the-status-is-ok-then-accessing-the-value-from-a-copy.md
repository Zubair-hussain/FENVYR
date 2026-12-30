# abseil-unchecked-statusor-access: Checking if the status is ok, then accessing the value from a copy

The criteria that the check uses is semantic, not syntactic. It
recognizes when a copy of the `StatusOr<T>` object being accessed is
known to have ok status. For example:

```cpp
void f(absl::StatusOr<int> x1) {
  if (x1.ok()) {
    absl::optional<int> x2 = x1;
    use(*x2);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

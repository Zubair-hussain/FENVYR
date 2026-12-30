# abseil-unchecked-statusor-access: Reasoning about integers

Because it uses a simple SAT solver, the check cannot reason about integer
inequalities. For instance, the following will result in a false positive:

```cpp
void f(int n, absl::StatusOr<int> x) {
   if (n > 0)
     CHECK_OK(x);
   if (n > 1)
     return *x;  // false positive
   return 0;
}
```

In fact, currently this is also the case if the two conditions are identical.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

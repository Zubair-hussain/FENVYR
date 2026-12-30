# abseil-unchecked-statusor-access: Accessing the value without checking the status

The check flags accesses to the value that are not locally guarded by a
status check:

```cpp
void f1(absl::StatusOr<int> x) {
  use(*x); // unsafe: it is unclear whether the status of `x` is ok.
}

void f2(absl::StatusOr<MyStruct> x) {
  use(x->member); // unsafe: it is unclear whether the status of `x` is ok.
}

void f3(absl::StatusOr<int> x) {
  use(x.value()); // unsafe: it is unclear whether the status of `x` is ok.
}
```

Use `ABSL_CHECK_OK` to signal that you knowingly want to crash on
non-OK values.

NOTE: Even though using `.value()` on a non-`ok()` `StatusOr` is defined
to crash, it is often unintentional. That is why our checker flags those as
well.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

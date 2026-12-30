# abseil-unchecked-statusor-access: Containers

The check is more strict than necessary when it comes to containers of
`StatusOr<T>` values. Simply checking that the status of an element of
a container is ok is not sufficient to deem accessing it safe. For
example:

```cpp
void f(std::vector<absl::StatusOr<int>> x) {
  if (x[0].ok()) {
    use(*x[0]); // unsafe: it is unclear whether the status of `x[0]` is ok.
  }
}
```

One needs to grab a reference to a particular object and use that
instead:

```cpp
void f(std::vector<absl::StatusOr<int>> x) {
  absl::StatusOr<int>& x0 = x[0];
  if (x0.ok()) {
    use(*x0);
  }
}
```

A future version could improve the understanding of more safe usage
patterns that involve containers.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

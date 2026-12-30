# abseil-unchecked-statusor-access: Relying on invariants of uncommon APIs

The check is unaware of invariants of uncommon APIs. For example:

```cpp
void f(Foo foo) {
  if (foo.HasProperty("bar")) {
    use(*foo.GetProperty("bar")); // unsafe: it is unclear whether the status of `foo.GetProperty("bar")` is ok.
  }
}
```

In such cases it is best to check explicitly that the status of the
`StatusOr<T>` object is ok. For example:

```cpp
void f(Foo foo) {
  if (const auto& property = foo.GetProperty("bar"); property.ok()) {
    use(*property);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

# bugprone-unchecked-optional-access: Do not rely on uncommon-API invariants

When uncommon APIs guarantee that an optional has contents, do not rely on it
-- instead, check explicitly that the optional object has a value. For example:

```c++
void f(Foo foo) {
  if (const auto& property = foo.GetProperty("bar")) {
    use(*property);
  }
}
```

instead of the `HasProperty`, `GetProperty`
pairing we saw above.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/unchecked-optional-access.html. Licence: Apache-2.0 with LLVM exceptions.

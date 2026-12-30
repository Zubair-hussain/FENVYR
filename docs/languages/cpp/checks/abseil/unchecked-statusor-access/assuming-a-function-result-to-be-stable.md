# abseil-unchecked-statusor-access: Assuming a function result to be stable

The check is aware that function results might not be stable. That is,
consecutive calls to the same function might return different values.
For example:

```cpp
void f(Foo foo) {
  if (foo.x().ok()) {
    use(*foo.x()); // unsafe: it is unclear whether the status of `foo.x()` is ok.
  }
}
```

In such cases it is best to store the result of the function call in a
local variable and use it to access the value. For example:

```cpp
void f(Foo foo) {
  if (const auto& x = foo.x(); x.ok()) {
    use(*x);
  }
}
```

The check **does** assume that `const`-qualified accessor functions
return a stable value if no non-const function was called between the
two calls:

```cpp
class Foo {
  const absl::StatusOr<int>& get() const {
    [...];
  }
}
void f(Foo foo) {
  if (foo.get().ok()) {
    use(*foo.get());
  }
}
```

If there is a call to a non-`const`-qualified function, the check
assumes the return value of the accessor was mutated.

```cpp
class Foo {
  const absl::StatusOr<int>& get() const {
    [...];
  }
  void mutate();
}
void f(Foo foo) {
  if (foo.get().ok()) {
    foo.mutate();
    use(*foo.get()); // unsafe: `mutate()` might have changed the state of the object
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.

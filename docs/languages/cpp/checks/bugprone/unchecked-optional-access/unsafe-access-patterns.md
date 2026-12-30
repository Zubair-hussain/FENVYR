# bugprone-unchecked-optional-access: Unsafe access patterns

### Access the value without checking if it exists

The check flags accesses to the value that are not locally guarded by
existence check:

```c++
void f(std::optional<int> opt) {
  use(*opt); // unsafe: it is unclear whether `opt` has a value.
}
```

### Access the value in the wrong branch

The check is aware of the state of an optional object in different
branches of the code. For example:

```c++
void f(std::optional<int> opt) {
  if (opt.has_value()) {
  } else {
    use(opt.value()); // unsafe: it is clear that `opt` does *not* have a value.
  }
}
```

### Assume a function result to be stable

The check is aware that function results might not be stable. That is,
consecutive calls to the same function might return different values.
For example:

```c++
void f(Foo foo) {
  if (foo.take().has_value()) {
    use(*foo.take()); // unsafe: it is unclear whether `foo.take()` has a value.
  }
}
```

#### Exception: accessor methods

The check assumes *accessor* methods of a class are stable, with a heuristic to
determine which methods are accessors. Specifically, parameter-free `const`
methods and smart pointer-like APIs (non `const` overloads of `*` when
there is a parallel `const` overload) are treated as accessors. Note that
this is not guaranteed to be safe -- but, it is widely used (safely) in
practice. Calls to non `const` methods are assumed to modify the state of
the object and affect the stability of earlier accessor calls.

### Rely on invariants of uncommon APIs

The check is unaware of invariants of uncommon APIs. For example:

```c++
void f(Foo foo) {
  if (foo.HasProperty("bar")) {
    use(*foo.GetProperty("bar")); // unsafe: it is unclear whether `foo.GetProperty("bar")` has a value.
  }
}
```

### Check if a value exists, then pass the optional to another function

The check relies on local reasoning. The check and value access must
both happen in the same function. An access is considered unsafe even if
the caller of the function performing the access ensures that the
optional has a value. For example:

```c++
void g(std::optional<int> opt) {
  use(*opt); // unsafe: it is unclear whether `opt` has a value.
}

void f(std::optional<int> opt) {
  if (opt.has_value()) {
    g(opt);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/unchecked-optional-access.html. Licence: Apache-2.0 with LLVM exceptions.

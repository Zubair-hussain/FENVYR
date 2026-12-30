# bugprone-unchecked-optional-access: Safe access patterns

### Check if a value exists, then access the value

The check recognizes all straightforward ways for checking if a value
exists and accessing the value contained in an optional object. For
example:

```c++
void f(std::optional<int> opt) {
  if (opt.has_value()) {
    use(*opt);
  }
}
```

### Check if a value exists, then access the value from a copy

The criteria that the check uses is semantic, not syntactic. It
recognizes when a copy of the optional object being accessed is known to
have a value. For example:

```c++
void f(std::optional<int> opt1) {
  if (opt1.has_value()) {
    std::optional<int> opt2 = opt1;
    use(*opt2);
  }
}
```

### Ensure that a value exists using common macros

The check is aware of common macros like `CHECK` and `DCHECK`. Those can be
used to ensure that an optional object has a value. For example:

```c++
void f(std::optional<int> opt) {
  DCHECK(opt.has_value());
  use(*opt);
}
```

### Ensure that a value exists, then access the value in a correlated branch

The check is aware of correlated branches in the code and can figure out
when an optional object is ensured to have a value on all execution
paths that lead to an access. For example:

```c++
void f(std::optional<int> opt) {
  bool safe = false;
  if (opt.has_value() && SomeOtherCondition()) {
    safe = true;
  }
  // ... more code...
  if (safe) {
    use(*opt);
  }
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/unchecked-optional-access.html. Licence: Apache-2.0 with LLVM exceptions.

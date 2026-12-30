# modernize-use-equals-default

Replaces default bodies of special member functions with `= default;`. The
explicitly defaulted function declarations enable more opportunities in
optimization, because the compiler might treat explicitly defaulted functions
as trivial.

```c++
struct A {
  A() {}
  ~A();
};
A::~A() {}

// becomes

struct A {
  A() = default;
  ~A();
};
A::~A() = default;
```

**Note:** Move-constructor and move-assignment operator are not supported yet.

## Options

**`IgnoreMacros`**

If set to `true`, the check will not give warnings inside macros and will
ignore special members with bodies contain macros or preprocessor directives.
Default is `true`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-equals-default.html. Licence: Apache-2.0 with LLVM exceptions.

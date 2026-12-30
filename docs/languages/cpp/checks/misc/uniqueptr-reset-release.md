# misc-uniqueptr-reset-release

Find and replace `unique_ptr::reset(release())` with `std::move()`.

Example:

```cpp
std::unique_ptr<Foo> x, y;
x.reset(y.release()); -> x = std::move(y);
```

If `y` is already rvalue, `std::move()` is not added. `x` and `y` can
also be `std::unique_ptr<Foo>*`.

## Options

**`IncludeStyle`**

A string specifying which include-style is used, `llvm` or `google`. Default
is `llvm`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/uniqueptr-reset-release.html. Licence: Apache-2.0 with LLVM exceptions.

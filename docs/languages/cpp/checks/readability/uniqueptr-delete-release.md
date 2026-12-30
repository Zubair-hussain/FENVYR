# readability-uniqueptr-delete-release

Replace `delete <unique_ptr>.release()` with `<unique_ptr> = nullptr`.
The latter is shorter, simpler and does not require use of raw pointer APIs.

```c++
std::unique_ptr<int> P;
delete P.release();

// becomes

std::unique_ptr<int> P;
P = nullptr;
```

## Options

**`PreferResetCall`**

When `true`, refactor by calling the reset member function instead of
assigning to `nullptr`. Default is `false`.

```c++
std::unique_ptr<int> P;
delete P.release();

// becomes

std::unique_ptr<int> P;
P.reset();
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/uniqueptr-delete-release.html. Licence: Apache-2.0 with LLVM exceptions.

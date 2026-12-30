# cppcoreguidelines-pro-bounds-avoid-unchecked-container-access

Finds calls to `operator[]` in STL containers and suggests replacing them
with safe alternatives.
Safe alternatives include STL `at` or GSL `at` functions, `begin()` or
`end()` functions, `range-for` loops, `std::span`, or an appropriate
function from `<algorithms>`.

For example, both

```c++
std::vector<int> a;
int b = a[4];
```

and

```c++
std::unique_ptr<vector> a;
int b = a[0];
```

will generate a warning.

STL containers for which `operator[]` is well-defined for all inputs are
excluded from this check (e.g.: `std::map::operator[]`).

This check enforces part of the [SL.con.3](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#slcon3-avoid-bounds-errors)
guideline and is part of the [Bounds Safety (Bounds 4)](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#pro-bounds-arrayindex)
profile from the C++ Core Guidelines.

## Options

**`ExcludeClasses`**

Semicolon-separated list of regular expressions matching class names that
overwrites the default exclusion list. Default is
`::std::map;::std::unordered_map;::std::flat_map`.

**`FixMode`**

Determines what fixes are suggested. Either `none`, `at` (use
`a.at(index)` if a fitting function exists) or `function` (use a
function `f(a, index)`). Default is `none`.

**`FixFunction`**

The function to use in the `function` mode. For C++23 and beyond, the
passed function must support the empty subscript operator, i.e., the case
where `a[]` becomes `f(a)`. `FixFunctionEmptyArgs` can be
used to override the suggested function in that case. Default is `gsl::at`.

**`FixFunctionEmptyArgs`**

The function to use in the `function` mode for the empty subscript operator
case in C++23 and beyond only. If no fixes should be made for empty
subscript operators, pass an empty string. In that case, only the warnings
will be printed. Default is the value of `FixFunction`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/pro-bounds-avoid-unchecked-container-access.html. Licence: Apache-2.0 with LLVM exceptions.

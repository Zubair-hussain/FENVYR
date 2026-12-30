# Overview: Ideas for new Tools

- C++ cast conversion tool. Will convert C-style casts (`(type) value`) to
  appropriate C++ cast (`static_cast`, `const_cast` or
  `reinterpret_cast`).

- Non-member `begin()` and `end()` conversion tool. Will convert
  `foo.begin()` into `begin(foo)` and similarly for `end()`, where
  `foo` is a standard container. We could also detect similar patterns for
  arrays.

- `tr1` removal tool. Will migrate source code from using TR1 library
  features to C++11 library. For example:

  ```c++
  #include <tr1/unordered_map>
  int main()
  {
      std::tr1::unordered_map <int, int> ma;
      std::cout << ma.size () << std::endl;
      return 0;
  }
  ```

  should be rewritten to:

  ```c++
  #include <unordered_map>
  int main()
  {
      std::unordered_map <int, int> ma;
      std::cout << ma.size () << std::endl;
      return 0;
  }
  ```

- A tool to remove `auto`. Will convert `auto` to an explicit type or add
  comments with deduced types. The motivation is that there are developers
  that don't want to use `auto` because they are afraid that they might lose
  control over their code.

- C++14: less verbose operator function objects ([N3421](http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2012/n3421.htm)).
  For example:

  ```c++
  sort(v.begin(), v.end(), greater<ValueType>());
  ```

  should be rewritten to:

  ```c++
  sort(v.begin(), v.end(), greater<>());
  ```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangTools.html. Licence: Apache-2.0 with LLVM exceptions.

# Clang Language Extensions: C++11 Attributes on using-declarations

Clang allows C++-style `[[]]` attributes to be written on using-declarations.
For instance:

```c++
[[clang::using_if_exists]] using foo::bar;
using foo::baz [[clang::using_if_exists]];
```

You can test for support for this extension with
`__has_extension(cxx_attributes_on_using_declarations)`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

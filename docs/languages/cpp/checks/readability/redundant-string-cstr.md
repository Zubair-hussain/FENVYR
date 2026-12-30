# readability-redundant-string-cstr

Finds unnecessary calls to `std::string::c_str()` and
`std::string::data()`.

## Options

**`StringParameterFunctions`**

A semicolon-separated list of regular expressions matching the
(fully qualified) names of function/method/operator, with the requirement
that any parameter currently accepting a `const char*` input should also
be able to accept `std::string` inputs, or proper overload candidates that
can do so should exist. This can be used to configure functions such as
`fmt::format`, `spdlog::logger::info`, or wrappers around these and
similar functions. The default value is the empty string.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/redundant-string-cstr.html. Licence: Apache-2.0 with LLVM exceptions.

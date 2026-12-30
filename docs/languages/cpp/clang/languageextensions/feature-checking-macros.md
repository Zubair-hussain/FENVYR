# Clang Language Extensions: Feature Checking Macros

Selecting an ISO language mode with `-std` still allows some language
extensions. Use `-pedantic-errors` to report diagnosed language extensions as
errors.

Language extensions can be very useful, but only if you know you can depend on
them. In order to allow fine-grained feature checks, we support three builtin
function-like macros. This allows you to directly test for a feature in your
code without having to resort to something like autoconf or fragile "compiler
version checks".

### `__has_builtin`

This function-like macro takes a single identifier argument that is the name of
a builtin function, a builtin pseudo-function (taking one or more type
arguments), or a builtin template.
It evaluates to 1 if the builtin is supported or 0 if not.
It can be used like this:

```c++
#ifndef __has_builtin         // Optional of course.
  #define __has_builtin(x) 0  // Compatibility with non-clang compilers.
#endif

...
#if __has_builtin(__builtin_trap)
  __builtin_trap();
#else
  abort();
#endif
...
```

**Note:** Prior to Clang 10, `__has_builtin` could not be used to detect most builtin
pseudo-functions.

`__has_builtin` should not be used to detect support for a builtin macro;
use `#ifdef` instead.

When compiling with target offloading, `__has_builtin` only considers the
currently active target.

### `__has_constexpr_builtin`

This function-like macro takes a single identifier argument that is the name of
a builtin function, a builtin pseudo-function (taking one or more type
arguments), or a builtin template.
It evaluates to 1 if the builtin is supported and can be constant evaluated or
0 if not. It can be used for writing conditionally constexpr code like this:

```c++
#ifndef __has_constexpr_builtin         // Optional of course.
  #define __has_constexpr_builtin(x) 0  // Compatibility with non-clang compilers.
#endif

...
#if __has_constexpr_builtin(__builtin_fmax)
  constexpr
#endif
  double money_fee(double amount) {
      return __builtin_fmax(amount * 0.03, 10.0);
  }
...
```

For example, `__has_constexpr_builtin` is used in libcxx's implementation of
the `<cmath>` header file to conditionally make a function constexpr whenever
the constant evaluation of the corresponding builtin (for example,
`std::fmax` calls `__builtin_fmax`) is supported in Clang.

### `__has_feature` and `__has_extension`

These function-like macros take a single identifier argument that is the name
of a feature. `__has_feature` evaluates to 1 if the feature is both
supported by Clang and standardized in the current language standard or 0 if
not (but see `below`), while
`__has_extension` evaluates to 1 if the feature is supported by Clang in the
current language (either as a language extension or a standard language
feature) or 0 if not. They can be used like this:

```c++
#ifndef __has_feature         // Optional of course.
  #define __has_feature(x) 0  // Compatibility with non-clang compilers.
#endif
#ifndef __has_extension
  #define __has_extension __has_feature // Compatibility with pre-3.0 compilers.
#endif

...
#if __has_feature(cxx_rvalue_references)
// This code will only be compiled with the -std=c++11 and -std=gnu++11
// options, because rvalue references are only standardized in C++11.
#endif

#if __has_extension(cxx_rvalue_references)
// This code will be compiled with the -std=c++11, -std=gnu++11, -std=c++98
// and -std=gnu++98 options, because rvalue references are supported as a
// language extension in C++98.
#endif
```

For backward compatibility, `__has_feature` can also be used to test
for support for non-standardized features, i.e., features not prefixed `c_`,
`cxx_` or `objc_`.

Another use of `__has_feature` is to check for compiler features not related
to the language standard, such as `AddressSanitizer`.

If the `-pedantic-errors` option is given, `__has_extension` is equivalent
to `__has_feature`.

The feature tag is described along with the language feature below.

The feature name or extension name can also be specified with a preceding and
following `__` (double underscore) to avoid interference from a macro with
the same name. For instance, `__cxx_rvalue_references__` can be used instead
of `cxx_rvalue_references`.

### `__has_cpp_attribute`

This function-like macro is available in C++20 by default, and is provided as an
extension in earlier language standards. It takes a single argument that is the
name of a double-square-bracket-style attribute. The argument can be either a
single identifier or a scoped identifier. If the attribute is supported, a
nonzero value is returned. If the attribute is a standards-based attribute, this
macro returns a nonzero value based on the year and month in which the attribute
was voted into the working draft. See [WG21 SD-6](https://isocpp.org/std/standing-documents/sd-6-sg10-feature-test-recommendations)
for the list of values returned for standards-based attributes. If the attribute
is not supported by the current compilation target, this macro evaluates to 0.
It can be used like this:

```c++
#ifndef __has_cpp_attribute         // For backwards compatibility
  #define __has_cpp_attribute(x) 0
#endif

...
#if __has_cpp_attribute(clang::fallthrough)
#define FALLTHROUGH [[clang::fallthrough]]
#else
#define FALLTHROUGH
#endif
...
```

The attribute scope tokens `clang` and `_Clang` are interchangeable, as are
the attribute scope tokens `gnu` and `__gnu__`. Attribute tokens in either
of these namespaces can be specified with a preceding and following `__`
(double underscore) to avoid interference from a macro with the same name. For
instance, `gnu::__const__` can be used instead of `gnu::const`.

### `__has_c_attribute`

This function-like macro takes a single argument that is the name of an
attribute exposed with the double square-bracket syntax in C mode. The argument
can either be a single identifier or a scoped identifier. If the attribute is
supported, a nonzero value is returned. If the attribute is not supported by the
current compilation target, this macro evaluates to 0. It can be used like this:

```c
#ifndef __has_c_attribute         // Optional of course.
  #define __has_c_attribute(x) 0  // Compatibility with non-clang compilers.
#endif

...
#if __has_c_attribute(fallthrough)
  #define FALLTHROUGH [[fallthrough]]
#else
  #define FALLTHROUGH
#endif
...
```

The attribute scope tokens `clang` and `_Clang` are interchangeable, as are
the attribute scope tokens `gnu` and `__gnu__`. Attribute tokens in either
of these namespaces can be specified with a preceding and following `__`
(double underscore) to avoid interference from a macro with the same name. For
instance, `gnu::__const__` can be used instead of `gnu::const`.

### `__has_attribute`

This function-like macro takes a single identifier argument that is the name of
a GNU-style attribute. It evaluates to 1 if the attribute is supported by the
current compilation target, or 0 if not. It can be used like this:

```c++
#ifndef __has_attribute         // Optional of course.
  #define __has_attribute(x) 0  // Compatibility with non-clang compilers.
#endif

...
#if __has_attribute(always_inline)
#define ALWAYS_INLINE __attribute__((always_inline))
#else
#define ALWAYS_INLINE
#endif
...
```

The attribute name can also be specified with a preceding and following `__`
(double underscore) to avoid interference from a macro with the same name. For
instance, `__always_inline__` can be used instead of `always_inline`.

### `__has_declspec_attribute`

This function-like macro takes a single identifier argument that is the name of
an attribute implemented as a Microsoft-style `__declspec` attribute. It
evaluates to 1 if the attribute is supported by the current compilation target,
or 0 if not. It can be used like this:

```c++
#ifndef __has_declspec_attribute         // Optional of course.
  #define __has_declspec_attribute(x) 0  // Compatibility with non-clang compilers.
#endif

...
#if __has_declspec_attribute(dllexport)
#define DLLEXPORT __declspec(dllexport)
#else
#define DLLEXPORT
#endif
...
```

The attribute name can also be specified with a preceding and following `__`
(double underscore) to avoid interference from a macro with the same name. For
instance, `__dllexport__` can be used instead of `dllexport`.

### `__is_identifier`

This function-like macro takes a single identifier argument that might be either
a reserved word or a regular identifier. It evaluates to 1 if the argument is just
a regular identifier and not a reserved word, in the sense that it can then be
used as the name of a user-defined function or variable. Otherwise it evaluates
to 0. It can be used like this:

```c++
...
#ifdef __is_identifier          // Compatibility with non-clang compilers.
  #if __is_identifier(__wchar_t)
    typedef wchar_t __wchar_t;
  #endif
#endif

__wchar_t WideCharacter;
...
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

# Clang Language Extensions: Non-standard C++11 Attributes

Clang's non-standard C++11 attributes live in the `clang` attribute
namespace.

Clang supports GCC's `gnu` attribute namespace. All GCC attributes which
are accepted with the `__attribute__((foo))` syntax are also accepted as
`[[gnu::foo]]`. This only extends to attributes which are specified by GCC
(see the list of [GCC function attributes](https://gcc.gnu.org/onlinedocs/gcc/Function-Attributes.html), [GCC variable
attributes](https://gcc.gnu.org/onlinedocs/gcc/Variable-Attributes.html), and
[GCC type attributes](https://gcc.gnu.org/onlinedocs/gcc/Type-Attributes.html)). As with the GCC
implementation, these attributes must appertain to the *declarator-id* in a
declaration, which means they must go either at the start of the declaration or
immediately after the name being declared.

For example, this applies the GNU `unused` attribute to `a` and `f`, and
also applies the GNU `noreturn` attribute to `f`.

Examples:

```c++
[[gnu::unused]] int a, f [[gnu::noreturn]] ();
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

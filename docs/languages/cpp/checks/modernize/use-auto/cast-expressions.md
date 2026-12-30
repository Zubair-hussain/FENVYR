# modernize-use-auto: Cast expressions

Frequently, when a variable is declared and initialized with a cast, the
variable type is written twice: in the declaration type and in the
cast expression. In this case, the declaration type can be replaced with
`auto` improving readability and maintainability.

```c++
TypeName *my_pointer = static_cast<TypeName>(my_param);

// becomes

auto *my_pointer = static_cast<TypeName>(my_param);
```

The check handles `static_cast`, `dynamic_cast`, `const_cast`,
`reinterpret_cast`, functional casts, C-style casts and function templates
that behave as casts, such as `llvm::dyn_cast`, `boost::lexical_cast` and
`gsl::narrow_cast`. Calls to function templates are considered to behave as
casts if the first template argument is explicit and is a type, and the
function returns that type, or a pointer or reference to it.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-auto.html. Licence: Apache-2.0 with LLVM exceptions.

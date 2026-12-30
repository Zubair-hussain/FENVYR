# Clang Language Extensions: Language Extensions Back-ported to Previous Standards

| Feature                                       | Feature Test Macro                 | Introduced In | Backported To |
| --------------------------------------------- | ---------------------------------- | ------------- | ------------- |
| variadic templates                            | `__cpp_variadic_templates`         | C++11         | C++03         |
| Alias templates                               | `__cpp_alias_templates`            | C++11         | C++03         |
| Non-static data member initializers           | `__cpp_nsdmi`                      | C++11         | C++03         |
| Range-based `for` loop                        | `__cpp_range_based_for`            | C++11         | C++03         |
| RValue references                             | `__cpp_rvalue_references`          | C++11         | C++03         |
| Attributes                                    | `__cpp_attributes`                 | C++11         | C++03         |
| Lambdas                                       | `__cpp_lambdas`                    | C++11         | C++03         |
| Generalized lambda captures                   | `__cpp_init_captures`              | C++14         | C++03         |
| Generic lambda expressions                    | `__cpp_generic_lambdas`            | C++14         | C++03         |
| variable templates                            | `__cpp_variable_templates`         | C++14         | C++03         |
| Binary literals                               | `__cpp_binary_literals`            | C++14         | C++03         |
| Relaxed constexpr                             | `__cpp_constexpr`                  | C++14         | C++11         |
| Static assert with no message                 | `__cpp_static_assert >= 201411L`   | C++17         | C++11         |
| Pack expansion in generalized lambda-capture  | `__cpp_init_captures`              | C++17         | C++03         |
| `if constexpr`                                | `__cpp_if_constexpr`               | C++17         | C++11         |
| fold expressions                              | `__cpp_fold_expressions`           | C++17         | C++03         |
| Lambda capture of `*this` by value            | `__cpp_capture_star_this`          | C++17         | C++03         |
| Attributes on enums                           | `__cpp_enumerator_attributes`      | C++17         | C++03         |
| Guaranteed copy elision                       | `__cpp_guaranteed_copy_elision`    | C++17         | C++03         |
| Hexadecimal floating literals                 | `__cpp_hex_float`                  | C++17         | C++03         |
| `inline` variables                            | `__cpp_inline_variables`           | C++17         | C++03         |
| Attributes on namespaces                      | `__cpp_namespace_attributes`       | C++17         | C++11         |
| Structured bindings                           | `__cpp_structured_bindings`        | C++17         | C++03         |
| template template arguments                   | `__cpp_template_template_args`     | C++17         | C++03         |
| Familiar template syntax for generic lambdas  | `__cpp_generic_lambdas`            | C++20         | C++03         |
| `static operator[]`                           | `__cpp_multidimensional_subscript` | C++20         | C++03         |
| Designated initializers                       | `__cpp_designated_initializers`    | C++20         | C++03         |
| Conditional `explicit`                        | `__cpp_conditional_explicit`       | C++20         | C++03         |
| `using enum`                                  | `__cpp_using_enum`                 | C++20         | C++03         |
| `auto` parameters                             |                                    | C++20         | C++03         |
| `if consteval`                                | `__cpp_if_consteval`               | C++23         | C++20         |
| `static operator()`                           | `__cpp_static_call_operator`       | C++23         | C++03         |
| Attributes on Lambda-Expressions              |                                    | C++23         | C++11         |
| Attributes on Structured Bindings             | `__cpp_structured_bindings`        | C++26         | C++03         |
| Packs in Structured Bindings                  | `__cpp_structured_bindings`        | C++26         | C++03         |
| Structured binding declaration as a condition | `__cpp_structured_bindings`        | C++26         | C++98         |
| Static assert with user-generated message     | `__cpp_static_assert >= 202306L`   | C++26         | C++11         |
| Pack Indexing                                 | `__cpp_pack_indexing`              | C++26         | C++03         |
| `= delete ("should have a reason");`          | `__cpp_deleted_function`           | C++26         | C++03         |
| Variadic Friends                              | `__cpp_variadic_friend`            | C++26         | C++03         |
| `#embed`                                      | `__cpp_pp_embed`                   | C++26         | C++03         |
|``auto()`` cast                                | `__cpp_auto_cast`                  | C++26         | C++03         |
| Pack Indexing for Template Names              | `__cpp_pack_indexing >= 202606L`   | C++2d         | C++03         |
| Defaulted postfix `++` and `--` operators     |                                    | C++2d         | C++03         |
| Octal literals prefixed with `0o` or `0O`     |                                    | C++2d         | C++03         |
| Designated initializers (N494)                |                                    | C99           | C89           |
| `_Complex` (N693)                             |                                    | C99           | C89, C++      |
| `_Bool` (N815)                                |                                    | C99           | C89           |
| Variable-length arrays (N683)                 |                                    | C99           | C89, C++      |
| Flexible array members                        |                                    | C99           | C89, C++      |
| static and type quals in arrays               |                                    | C99           | C89           |
| `long long` (N601)                            |                                    | C99           | C89           |
| Hexadecimal floating constants (N308)         |                                    | C99           | C89           |
| Compound literals (N716)                      |                                    | C99           | C89, C++      |
| `//` comments (N644)                          |                                    | C99           | C89           |
| Mixed declarations and code (N740)            |                                    | C99           | C89           |
| init-statement in for (N740)                  |                                    | C99           | C89           |
| Variadic macros (N707)                        |                                    | C99           | C89           |
| Empty macro arguments (N570)                  |                                    | C99           | C89           |
| Trailing comma in enum declaration            |                                    | C99           | C89           |
| Implicit `return 0` in `main`                 |                                    | C99           | C89           |
| `__func__` (N611)                             |                                    | C99           | C89           |
| `_Generic` (N1441)                            |                                    | C11           | C89, C++      |
| `_Static_assert` (N1330)                      |                                    | C11           | C89, C++      |
| `_Atomic` (N1485)                             |                                    | C11           | C89, C++      |
| `_Thread_local` (N1364)                       |                                    | C11           | C89, C++      |
| Array & element qualification (N2607)         |                                    | C23           | C89           |
| Attributes (N2335)                            |                                    | C23           | C89           |
| `#embed` (N3017)                              |                                    | C23           | C89           |
| Enum with fixed underlying type (N3030)       |                                    | C23           | C89           |
| `#warning` (N2686)                            |                                    | C23           | C89           |
| `_BitInt` (N3035)                             |                                    | C23           | C89, C++      |
| Binary literals (N2549)                       |                                    | C23           | C89           |
| Unnamed parameters in a function definition   |                                    | C23           | C89           |
| Free positioning of labels (N2508)            |                                    | C23           | C89           |
| `#elifdef` (N2645)                            |                                    | C23           | C89           |
| `__has_include` (N2799)                       |                                    | C23           | C89           |
| Octal literals prefixed with `0o` or `0O`     |                                    | C2y           | C89           |
| `_Countof` (N3369, N3469)                     |                                    | C2y           | C89           |
| `_Generic` with a type operand (N3260)        |                                    | C2y           | C89, C++      |
| `++`/`--` on `_Complex` value (N3259)         |                                    | C2y           | C89, C++      |
| `__COUNTER__` (N3457)                         |                                    | C2y           | C89, C++      |
| If declarations (N3356)                       |                                    | C2y           | C89           |

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

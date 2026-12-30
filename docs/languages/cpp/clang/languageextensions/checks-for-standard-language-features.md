# Clang Language Extensions: Checks for Standard Language Features

The `__has_feature` macro can be used to query if certain standard language
features are enabled. The `__has_extension` macro can be used to query if
language features are available as an extension when compiling for a standard
which does not provide them. The features which can be tested are listed here.

Since Clang 3.4, the C++ SD-6 feature test macros are also supported.
These are macros with names of the form `__cpp_<feature_name>`, and are
intended to be a portable way to query the supported features of the compiler.
See [the C++ status page](https://clang.llvm.org/cxx_status.html#ts) for
information on the version of SD-6 supported by each Clang release, and the
macros provided by that revision of the recommendations.

### C++98

The features listed below are part of the C++98 standard. These features are
enabled by default when compiling C++ code.

#### C++ exceptions

Use `__has_feature(cxx_exceptions)` to determine if C++ exceptions have been
enabled. For example, compiling code with `-fno-exceptions` disables C++
exceptions.

#### C++ RTTI

Use `__has_feature(cxx_rtti)` to determine if C++ RTTI has been enabled. For
example, compiling code with `-fno-rtti` disables the use of RTTI.

### C++11

The features listed below are part of the C++11 standard. As a result, all
these features are enabled with the `-std=c++11` or `-std=gnu++11` option
when compiling C++ code.

#### C++11 SFINAE includes access control

Use `__has_feature(cxx_access_control_sfinae)` or
`__has_extension(cxx_access_control_sfinae)` to determine whether
access-control errors (e.g., calling a private constructor) are considered to
be template argument deduction errors (aka SFINAE errors), per [C++ DR1170](http://www.open-std.org/jtc1/sc22/wg21/docs/cwg_defects.html#1170).

#### C++11 alias templates

Use `__has_feature(cxx_alias_templates)` or
`__has_extension(cxx_alias_templates)` to determine if support for C++11's
alias declarations and alias templates is enabled.

#### C++11 alignment specifiers

Use `__has_feature(cxx_alignas)` or `__has_extension(cxx_alignas)` to
determine if support for alignment specifiers using `alignas` is enabled.

Use `__has_feature(cxx_alignof)` or `__has_extension(cxx_alignof)` to
determine if support for the `alignof` keyword is enabled.

#### C++11 attributes

Use `__has_feature(cxx_attributes)` or `__has_extension(cxx_attributes)` to
determine if support for attribute parsing with C++11's square bracket notation
is enabled.

#### C++11 generalized constant expressions

Use `__has_feature(cxx_constexpr)` to determine if support for generalized
constant expressions (e.g., `constexpr`) is enabled.

#### C++11 `decltype()`

Use `__has_feature(cxx_decltype)` or `__has_extension(cxx_decltype)` to
determine if support for the `decltype()` specifier is enabled. C++11's
`decltype` does not require type-completeness of a function call expression.
Use `__has_feature(cxx_decltype_incomplete_return_types)` or
`__has_extension(cxx_decltype_incomplete_return_types)` to determine if
support for this feature is enabled.

#### C++11 default template arguments in function templates

Use `__has_feature(cxx_default_function_template_args)` or
`__has_extension(cxx_default_function_template_args)` to determine if support
for default template arguments in function templates is enabled.

#### C++11 `default`ed functions

Use `__has_feature(cxx_defaulted_functions)` or
`__has_extension(cxx_defaulted_functions)` to determine if support for
defaulted function definitions (with `= default`) is enabled.

#### C++11 delegating constructors

Use `__has_feature(cxx_delegating_constructors)` to determine if support for
delegating constructors is enabled.

#### C++11 `deleted` functions

Use `__has_feature(cxx_deleted_functions)` or
`__has_extension(cxx_deleted_functions)` to determine if support for deleted
function definitions (with `= delete`) is enabled.

#### C++11 explicit conversion functions

Use `__has_feature(cxx_explicit_conversions)` to determine if support for
`explicit` conversion functions is enabled.

#### C++11 generalized initializers

Use `__has_feature(cxx_generalized_initializers)` to determine if support for
generalized initializers (using braced lists and `std::initializer_list`) is
enabled.

#### C++11 implicit move constructors/assignment operators

Use `__has_feature(cxx_implicit_moves)` to determine if Clang will implicitly
generate move constructors and move assignment operators where needed.

#### C++11 inheriting constructors

Use `__has_feature(cxx_inheriting_constructors)` to determine if support for
inheriting constructors is enabled.

#### C++11 inline namespaces

Use `__has_feature(cxx_inline_namespaces)` or
`__has_extension(cxx_inline_namespaces)` to determine if support for inline
namespaces is enabled.

#### C++11 lambdas

Use `__has_feature(cxx_lambdas)` or `__has_extension(cxx_lambdas)` to
determine if support for lambdas is enabled.

#### C++11 local and unnamed types as template arguments

Use `__has_feature(cxx_local_type_template_args)` or
`__has_extension(cxx_local_type_template_args)` to determine if support for
local and unnamed types as template arguments is enabled.

#### C++11 noexcept

Use `__has_feature(cxx_noexcept)` or `__has_extension(cxx_noexcept)` to
determine if support for noexcept exception specifications is enabled.

#### C++11 in-class non-static data member initialization

Use `__has_feature(cxx_nonstatic_member_init)` to determine whether in-class
initialization of non-static data members is enabled.

#### C++11 `nullptr`

Use `__has_feature(cxx_nullptr)` or `__has_extension(cxx_nullptr)` to
determine if support for `nullptr` is enabled.

#### C++11 `override control`

Use `__has_feature(cxx_override_control)` or
`__has_extension(cxx_override_control)` to determine if support for the
override control keywords is enabled.

#### C++11 reference-qualified functions

Use `__has_feature(cxx_reference_qualified_functions)` or
`__has_extension(cxx_reference_qualified_functions)` to determine if support
for reference-qualified functions (e.g., member functions with `&` or `&&`
applied to `*this`) is enabled.

#### C++11 range-based `for` loop

Use `__has_feature(cxx_range_for)` or `__has_extension(cxx_range_for)` to
determine if support for the range-based for loop is enabled.

#### C++11 raw string literals

Use `__has_feature(cxx_raw_string_literals)` to determine if support for raw
string literals (e.g., `R"x(foo\bar)x"`) is enabled.

#### C++11 rvalue references

Use `__has_feature(cxx_rvalue_references)` or
`__has_extension(cxx_rvalue_references)` to determine if support for rvalue
references is enabled.

#### C++11 `static_assert()`

Use `__has_feature(cxx_static_assert)` or
`__has_extension(cxx_static_assert)` to determine if support for compile-time
assertions using `static_assert` is enabled.

#### C++11 `thread_local`

Use `__has_feature(cxx_thread_local)` to determine if support for
`thread_local` variables is enabled.

#### C++11 type inference

Use `__has_feature(cxx_auto_type)` or `__has_extension(cxx_auto_type)` to
determine C++11 type inference is supported using the `auto` specifier. If
this is disabled, `auto` will instead be a storage class specifier, as in C
or C++98.

#### C++11 strongly typed enumerations

Use `__has_feature(cxx_strong_enums)` or
`__has_extension(cxx_strong_enums)` to determine if support for strongly
typed, scoped enumerations is enabled.

#### C++11 trailing return type

Use `__has_feature(cxx_trailing_return)` or
`__has_extension(cxx_trailing_return)` to determine if support for the
alternate function declaration syntax with trailing return type is enabled.

#### C++11 Unicode string literals

Use `__has_feature(cxx_unicode_literals)` to determine if support for Unicode
string literals is enabled.

#### C++11 unrestricted unions

Use `__has_feature(cxx_unrestricted_unions)` to determine if support for
unrestricted unions is enabled.

#### C++11 user-defined literals

Use `__has_feature(cxx_user_literals)` to determine if support for
user-defined literals is enabled.

#### C++11 variadic templates

Use `__has_feature(cxx_variadic_templates)` or
`__has_extension(cxx_variadic_templates)` to determine if support for
variadic templates is enabled.

### C++14

The features listed below are part of the C++14 standard. As a result, all
these features are enabled with the `-std=C++14` or `-std=gnu++14` option
when compiling C++ code.

#### C++14 binary literals

Use `__has_feature(cxx_binary_literals)` or
`__has_extension(cxx_binary_literals)` to determine whether
binary literals (for instance, `0b10010`) are recognized. Clang supports this
feature as an extension in all language modes.

#### C++14 contextual conversions

Use `__has_feature(cxx_contextual_conversions)` or
`__has_extension(cxx_contextual_conversions)` to determine if the C++14 rules
are used when performing an implicit conversion for an array bound in a
*new-expression*, the operand of a *delete-expression*, an integral constant
expression, or a condition in a `switch` statement.

#### C++14 decltype(auto)

Use `__has_feature(cxx_decltype_auto)` or
`__has_extension(cxx_decltype_auto)` to determine if support
for the `decltype(auto)` placeholder type is enabled.

#### C++14 default initializers for aggregates

Use `__has_feature(cxx_aggregate_nsdmi)` or
`__has_extension(cxx_aggregate_nsdmi)` to determine if support
for default initializers in aggregate members is enabled.

#### C++14 digit separators

Use `__cpp_digit_separators` to determine if support for digit separators
using single quotes (for instance, `10'000`) is enabled. At this time, there
is no corresponding `__has_feature` name.

#### C++14 generalized lambda capture

Use `__has_feature(cxx_init_captures)` or
`__has_extension(cxx_init_captures)` to determine if support for
lambda captures with explicit initializers is enabled
(for instance, `[n(0)] { return ++n; }`).

#### C++14 generic lambdas

Use `__has_feature(cxx_generic_lambdas)` or
`__has_extension(cxx_generic_lambdas)` to determine if support for generic
(polymorphic) lambdas is enabled
(for instance, `[] (auto x) { return x + 1; }`).

#### C++14 relaxed constexpr

Use `__has_feature(cxx_relaxed_constexpr)` or
`__has_extension(cxx_relaxed_constexpr)` to determine if variable
declarations, local variable modification, and control flow constructs
are permitted in `constexpr` functions.

#### C++14 return type deduction

Use `__has_feature(cxx_return_type_deduction)` or
`__has_extension(cxx_return_type_deduction)` to determine if support
for return type deduction for functions (using `auto` as a return type)
is enabled.

#### C++14 runtime-sized arrays

Use `__has_feature(cxx_runtime_array)` or
`__has_extension(cxx_runtime_array)` to determine if support
for arrays of runtime bound (a restricted form of variable-length arrays)
is enabled.
Clang's implementation of this feature is incomplete.

#### C++14 variable templates

Use `__has_feature(cxx_variable_templates)` or
`__has_extension(cxx_variable_templates)` to determine if support for
templated variable declarations is enabled.

#### C++ type aware allocators

Use `__has_extension(cxx_type_aware_allocators)` to determine the existence of
support for the future C++2d type aware allocator feature. For full details, see
`C++ Type Aware Allocators` for additional details.

### C11

The features listed below are part of the C11 standard. As a result, all these
features are enabled with the `-std=c11` or `-std=gnu11` option when
compiling C code. Additionally, because these features are all
backward-compatible, they are available as extensions in all language modes.

#### C11 alignment specifiers

Use `__has_feature(c_alignas)` or `__has_extension(c_alignas)` to determine
if support for alignment specifiers using `_Alignas` is enabled.

Use `__has_feature(c_alignof)` or `__has_extension(c_alignof)` to determine
if support for the `_Alignof` keyword is enabled.

#### C11 atomic operations

Use `__has_feature(c_atomic)` or `__has_extension(c_atomic)` to determine
if support for atomic types using `_Atomic` is enabled. Clang also provides
`a set of builtins` which can be used to implement
the `<stdatomic.h>` operations on `_Atomic` types. Use
`__has_include(<stdatomic.h>)` to determine if C11's `<stdatomic.h>` header
is available.

Clang will use the system's `<stdatomic.h>` header when one is available, and
will otherwise use its own. When using its own, implementations of the atomic
operations are provided as macros. In the cases where C11 also requires a real
function, this header provides only the declaration of that function (along
with a shadowing macro implementation), and you must link to a library which
provides a definition of the function if you use it instead of the macro.

#### C11 generic selections

Use `__has_feature(c_generic_selections)` or
`__has_extension(c_generic_selections)` to determine if support for generic
selections is enabled.

As an extension, the C11 generic selection expression is available in all
languages supported by Clang. The syntax is the same as that given in the C11
standard.

In C, type compatibility is decided according to the rules given in the
appropriate standard, but in C++, which lacks the type compatibility rules used
in C, types are considered compatible only if they are equivalent.

Clang also supports an extended form of `_Generic` with a controlling type
rather than a controlling expression. Unlike with a controlling expression, a
controlling type argument does not undergo any conversions and thus is suitable
for use when trying to match qualified types, incomplete types, or function
types. Variable-length array types lack the necessary compile-time information
to resolve which association they match with and thus are not allowed as a
controlling type argument.

Use `__has_extension(c_generic_selection_with_controlling_type)` to determine
if support for this extension is enabled.

#### C11 `_Static_assert()`

Use `__has_feature(c_static_assert)` or `__has_extension(c_static_assert)`
to determine if support for compile-time assertions using `_Static_assert` is
enabled.

#### C11 `_Thread_local`

Use `__has_feature(c_thread_local)` or `__has_extension(c_thread_local)`
to determine if support for `_Thread_local` variables is enabled.

### C2y

The features listed below are part of the C2y standard. As a result, all these
features are enabled with the `-std=c2y` or `-std=gnu2y` option when
compiling C code.

#### C2y `_Countof`

Use `__has_feature(c_countof)` (in C2y or later mode) or
`__has_extension(c_countof)` (in C23 or earlier mode) to determine if support
for the `_Countof` operator is enabled. This feature is not available in C++
mode.

### Modules

Use `__has_feature(modules)` to determine if Modules have been enabled.
For example, compiling code with `-fmodules` enables the use of Modules.

More information can be found [here](Modules.md).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

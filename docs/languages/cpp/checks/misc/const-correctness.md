# misc-const-correctness

Finds local variables and function parameters which could be declared as
`const` but are not.

Declaring variables as `const` is required or recommended by many coding
guidelines, such as:
[ES.25](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#es25-declare-an-object-const-or-constexpr-unless-you-want-to-modify-its-value-later-on)
from the C++ Core Guidelines.

Please note that this check's analysis is type-based only. Variables that are
not modified but used to create a non-const handle that might escape the scope
are not diagnosed as potential `const`.

```c++
// Declare a variable, which is not ``const`` ...
int i = 42;
// but use it as read-only. This means that `i` can be declared ``const``.
int result = i * i;       // Before transformation
int const result = i * i; // After transformation
```

The check can analyze values, pointers and references and pointees:

```c++
// Normal values like built-ins or objects.
int potential_const_int = 42;       // Before transformation
int const potential_const_int = 42; // After transformation
int copy_of_value = potential_const_int;

MyClass could_be_const;       // Before transformation
MyClass const could_be_const; // After transformation
could_be_const.const_qualified_method();

// References can be declared const as well.
int &reference_value = potential_const_int;       // Before transformation
int const& reference_value = potential_const_int; // After transformation
int another_copy = reference_value;

// The similar semantics of pointers are analyzed.
int *pointer_variable = &potential_const_int; // Before transformation
int const*const pointer_variable = &potential_const_int; // After transformation, both pointer itself and pointee are supported.
int last_copy = *pointer_variable;
```

The automatic code transformation is only applied to variables that are
declared in single declarations. You may want to prepare your code base with
`readability-isolate-declaration` first.

Note that there is the check
`cppcoreguidelines-avoid-non-const-global-variables`
to enforce `const` correctness on all globals.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/const-correctness.html. Licence: Apache-2.0 with LLVM exceptions.

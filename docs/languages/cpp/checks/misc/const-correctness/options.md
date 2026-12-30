# misc-const-correctness: Options

**`AnalyzeValues`**

Enable or disable the analysis of ordinary value variables, like
`int i = 42;`. Default is `true`.

```c++
// Warning
int i = 42;
// No warning
int const i = 42;

// Warning
int a[] = {42, 42, 42};
// No warning
int const a[] = {42, 42, 42};
```

**`AnalyzeReferences`**

Enable or disable the analysis of reference variables, like
`int &ref = i;`. Default is `true`.

```c++
int i = 42;
// Warning
int& ref = i;
// No warning
int const& ref = i;
```

**`AnalyzePointers`**

Enable or disable the analysis of pointers variables, like
`int *ptr = &i;`. For specific checks, see
`WarnPointersAsValues` and `WarnPointersAsPointers`.
Default is `true`.

**`AnalyzeAutoVariables`**

Enable or disable the analysis of variables declared with `auto`,
such as `auto i = 10;` or `auto *ptr = &i`. Default is `true`.

**`AnalyzeLambdas`**

Enable or disable the analysis of lambda variables, like
`auto f = [] { return 10; };`. For this option to have any
effect, `AnalyzeAutoVariables` must be `true` as well.
Default is `true`.

**`AnalyzeParameters`**

Enable or disable the analysis of function parameters, like
`void foo(int* ptr)`. Only reference and pointer parameters are analyzed.
Unnamed parameters, parameters of `main`, member functions (including
constructors) and lambdas are excluded from the analysis. Default is `true`.

```c++
// Warning
void function(int& param) {}
// No warning
void function(const int& param, int&) {}
```

**`WarnPointersAsValues`**

This option enables the suggestion for `const` of the pointer itself.
Pointer values have two possibilities to be `const`, the pointer
and the value pointing to. Default is `false`.

```c++
int value = 42;

// Warning
const int * pointer_variable = &value;
// No warning
const int *const pointer_variable = &value;
```

**`WarnPointersAsPointers`**

This option enables the suggestion for `const` of the value pointing to.
Requires `AnalyzePointers` to be `true`. Default is `true`.

```c++
int value = 42;

// No warning
const int *const pointer_variable = &value;
// Warning
int *const pointer_variable = &value;
```

**`TransformValues`**

Provides fix-it hints for value types that automatically add `const` if
its a single declaration. Default is `true`.

```c++
// Before
int value = 42;
// After
int const value = 42;

// Before
int a[] = {42, 42, 42};
// After
int const a[] = {42, 42, 42};

// Result is modified later in its life-time. No diagnostic and fixit hint will be emitted.
int result = value * 3;
result -= 10;
```

**`TransformReferences`**

Provides fix-it hints for reference types that automatically add `const` if
its a single declaration. Default is `true`.

```c++
// This variable could still be a constant. But because there is a non-const reference to
// it, it can not be transformed (yet).
int value = 42;
// The reference 'ref_value' is not modified and can be made 'const int &ref_value = value;'
// Before
int &ref_value = value;
// After
int const &ref_value = value;

// Result is modified later in its life-time. No diagnostic and fixit hint will be emitted.
int result = ref_value * 3;
result -= 10;
```

**`TransformPointersAsValues`**

Provides fix-it hints for pointers if their pointee is not changed. This does
not analyze if the value-pointed-to is unchanged!
Requires `WarnPointersAsValues` to be `true`. Default is `false`.

```c++
int value = 42;

// Before
const int * pointer_variable = &value;
// After
const int *const pointer_variable = &value;

// Before
const int * a[] = {&value, &value};
// After
const int *const a[] = {&value, &value};

// Before
int *ptr_value = &value;
// After
int *const ptr_value = &value;

int result = 100 * (*ptr_value); // Does not modify the pointer itself.
// This modification of the pointee is still allowed and not diagnosed.
*ptr_value = 0;

// The following pointer may not become a 'int *const'.
int *changing_pointee = &value;
changing_pointee = &result;
```

**`TransformPointersAsPointers`**

Provides fix-it hints for pointers if the value it pointing to is not changed.
Requires `WarnPointersAsPointers` to be `true`. Default is `false`.

```c++
int value = 42;

// Before
int * pointer_variable = &value;
// After
const int * pointer_variable = &value;

// Before
int * a[] = {&value, &value};
// After
const int * a[] = {&value, &value};
```

**`AllowedTypes`**

A semicolon-separated list of names of types that will be excluded from
const-correctness checking. Regular expressions are accepted, e.g.
`[Rr]ef(erence)?$` matches every type with suffix `Ref`, `ref`,
`Reference` and `reference`. If a name in the list contains the sequence
`::`, it is matched against the qualified type name
(i.e. `namespace::Type`), otherwise it is matched against only the type
name (i.e. `Type`). Default is empty string.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/const-correctness.html. Licence: Apache-2.0 with LLVM exceptions.

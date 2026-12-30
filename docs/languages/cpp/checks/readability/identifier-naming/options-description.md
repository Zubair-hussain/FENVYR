# readability-identifier-naming: Options description

A detailed description of each option is presented below:

**`DefaultCase`**

When defined, the check will ensure all names by default conform to the
selected casing.

**`DefaultPrefix`**

When defined, the check will ensure all names by default will add the
prefix with the given value (regardless of casing).

**`DefaultIgnoredRegexp`**

Identifier naming checks won't be enforced for all names by default
matching this regular expression.

**`DefaultSuffix`**

When defined, the check will ensure all names by default will add the
suffix with the given value (regardless of casing).

**`DefaultHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

**`AbstractClassCase`**

When defined, the check will ensure abstract class names conform to the
selected casing.

**`AbstractClassPrefix`**

When defined, the check will ensure abstract class names will add the
prefix with the given value (regardless of casing).

**`AbstractClassIgnoredRegexp`**

Identifier naming checks won't be enforced for abstract class names
matching this regular expression.

**`AbstractClassSuffix`**

When defined, the check will ensure abstract class names will add the
suffix with the given value (regardless of casing).

**`AbstractClassHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`AbstractClassCase`](#readability-identifier-naming-abstract-class-case) of `lower_case`
- [`AbstractClassPrefix`](#readability-identifier-naming-abstract-class-prefix) of `pre_`
- [`AbstractClassSuffix`](#readability-identifier-naming-abstract-class-suffix) of `_post`
- [`AbstractClassHungarianPrefix`](#readability-identifier-naming-abstract-class-hungarian-prefix) of `On`

Identifies and/or transforms abstract class names as follows:

Before:

```c++
class ABSTRACT_CLASS {
public:
  ABSTRACT_CLASS();
};
```

After:

```c++
class pre_abstract_class_post {
public:
  pre_abstract_class_post();
};
```

**`AggressiveDependentMemberLookup`**

When `true`, the check will look in dependent base classes for dependent
member references that need changing. This can lead to errors with template
specializations. Default is `false`.

For example using values of:

- [`ClassMemberCase`](#readability-identifier-naming-class-member-case) of `lower_case`

Before:

```c++
template <typename T>
struct Base {
  T BadNamedMember;
};

template <typename T>
struct Derived : Base<T> {
  void reset() {
    this->BadNamedMember = 0;
  }
};
```

After if [`AggressiveDependentMemberLookup`](#readability-identifier-naming-aggressive-dependent-member-lookup) is `false`:

```c++
template <typename T>
struct Base {
  T bad_named_member;
};

template <typename T>
struct Derived : Base<T> {
  void reset() {
    this->BadNamedMember = 0;
  }
};
```

After if [`AggressiveDependentMemberLookup`](#readability-identifier-naming-aggressive-dependent-member-lookup) is `true`:

```c++
template <typename T>
struct Base {
  T bad_named_member;
};

template <typename T>
struct Derived : Base<T> {
  void reset() {
    this->bad_named_member = 0;
  }
};
```

**`AllowTrailingUnderscore`**

When `true`, a single trailing underscore is allowed on any identifier, in
addition to whatever casing, prefix and suffix are otherwise configured for
its kind.

For example using values:

- [`AllowTrailingUnderscore`](#readability-identifier-naming-allow-trailing-underscore)
  is `true`
- [`LocalVariableCase`](#readability-identifier-naming-local-variable-case) is
  `camelBack`

Transforms names as follows:

Before:

```c++
void f(int value) {
  int Value_ = value;
}
```

After:

```c++
void f(int value) {
  int value_ = value;
}
```

**`CheckAnonFieldInParent`**

When `true`, fields in anonymous records (i.e. anonymous
unions and structs) will be treated as names in the enclosing scope
rather than public members of the anonymous record for the purpose
of name checking.

For example:

```c++
class Foo {
private:
  union {
    int iv_;
    float fv_;
  };
};
```

If [`CheckAnonFieldInParent`](#readability-identifier-naming-check-anon-field-in-parent) is `false`, you may get warnings
that `iv_` and `fv_` are not coherent to public member names, because
`iv_` and `fv_` are public members of the anonymous union. When
[`CheckAnonFieldInParent`](#readability-identifier-naming-check-anon-field-in-parent) is `true`, `iv_` and `fv_` will be
treated as private data members of `Foo` for the purpose of name checking
and thus no warnings will be emitted.

**`ClassCase`**

When defined, the check will ensure class names conform to the
selected casing.

**`ClassPrefix`**

When defined, the check will ensure class names will add the
prefix with the given value (regardless of casing).

**`ClassIgnoredRegexp`**

Identifier naming checks won't be enforced for class names matching
this regular expression.

**`ClassSuffix`**

When defined, the check will ensure class names will add the
suffix with the given value (regardless of casing).

**`ClassHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ClassCase`](#readability-identifier-naming-class-case) of `lower_case`
- [`ClassPrefix`](#readability-identifier-naming-class-prefix) of `pre_`
- [`ClassSuffix`](#readability-identifier-naming-class-suffix) of `_post`
- [`ClassHungarianPrefix`](#readability-identifier-naming-class-hungarian-prefix) of `On`

Identifies and/or transforms class names as follows:

Before:

```c++
class FOO {
public:
  FOO();
  ~FOO();
};
```

After:

```c++
class pre_foo_post {
public:
  pre_foo_post();
  ~pre_foo_post();
};
```

**`ClassConstexprCase`**

When defined, the check will ensure class `constexpr` names conform to
the selected casing.

**`ClassConstexprPrefix`**

When defined, the check will ensure class `constexpr` names will add the
prefix with the given value (regardless of casing).

**`ClassConstexprIgnoredRegexp`**

Identifier naming checks won't be enforced for class `constexpr` names
matching this regular expression.

**`ClassConstexprSuffix`**

When defined, the check will ensure class `constexpr` names will add the
suffix with the given value (regardless of casing).

**`ClassConstexprHungarianPrefix`**

When enabled, the check ensures that the declared identifier will have a
Hungarian notation prefix based on the declared type.

For example using values of:

- [`ClassConstexprCase`](#readability-identifier-naming-class-constexpr-case) of `lower_case`
- [`ClassConstexprPrefix`](#readability-identifier-naming-class-constexpr-prefix) of `pre_`
- [`ClassConstexprSuffix`](#readability-identifier-naming-class-constexpr-suffix) of `_post`
- [`ClassConstexprHungarianPrefix`](#readability-identifier-naming-class-constexpr-hungarian-prefix) of `On`

Identifies and/or transforms class `constexpr` variable names as follows:

Before:

```c++
class FOO {
public:
  static constexpr int CLASS_CONSTEXPR;
};
```

After:

```c++
class FOO {
public:
  static const int pre_class_constexpr_post;
};
```

**`ClassConstantCase`**

When defined, the check will ensure class constant names conform to the
selected casing.

**`ClassConstantPrefix`**

When defined, the check will ensure class constant names will add the
prefix with the given value (regardless of casing).

**`ClassConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for class constant names
matching this regular expression.

**`ClassConstantSuffix`**

When defined, the check will ensure class constant names will add the
suffix with the given value (regardless of casing).

**`ClassConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ClassConstantCase`](#readability-identifier-naming-class-constant-case) of `lower_case`
- [`ClassConstantPrefix`](#readability-identifier-naming-class-constant-prefix) of `pre_`
- [`ClassConstantSuffix`](#readability-identifier-naming-class-constant-suffix) of `_post`
- [`ClassConstantHungarianPrefix`](#readability-identifier-naming-class-constant-hungarian-prefix) of `On`

Identifies and/or transforms class constant names as follows:

Before:

```c++
class FOO {
public:
  static const int CLASS_CONSTANT;
};
```

After:

```c++
class FOO {
public:
  static const int pre_class_constant_post;
};
```

**`ClassMemberCase`**

When defined, the check will ensure class member names conform to the
selected casing.

**`ClassMemberPrefix`**

When defined, the check will ensure class member names will add the
prefix with the given value (regardless of casing).

**`ClassMemberIgnoredRegexp`**

Identifier naming checks won't be enforced for class member names
matching this regular expression.

**`ClassMemberSuffix`**

When defined, the check will ensure class member names will add the
suffix with the given value (regardless of casing).

**`ClassMemberHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ClassMemberCase`](#readability-identifier-naming-class-member-case) of `lower_case`
- [`ClassMemberPrefix`](#readability-identifier-naming-class-member-prefix) of `pre_`
- [`ClassMemberSuffix`](#readability-identifier-naming-class-member-suffix) of `_post`
- [`ClassMemberHungarianPrefix`](#readability-identifier-naming-class-member-hungarian-prefix) of `On`

Identifies and/or transforms class member names as follows:

Before:

```c++
class FOO {
public:
  static int CLASS_CONSTANT;
};
```

After:

```c++
class FOO {
public:
  static int pre_class_constant_post;
};
```

**`ClassMethodCase`**

When defined, the check will ensure class method names conform to the
selected casing.

**`ClassMethodPrefix`**

When defined, the check will ensure class method names will add the
prefix with the given value (regardless of casing).

**`ClassMethodIgnoredRegexp`**

Identifier naming checks won't be enforced for class method names
matching this regular expression.

**`ClassMethodSuffix`**

When defined, the check will ensure class method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ClassMethodCase`](#readability-identifier-naming-class-method-case) of `lower_case`
- [`ClassMethodPrefix`](#readability-identifier-naming-class-method-prefix) of `pre_`
- [`ClassMethodSuffix`](#readability-identifier-naming-class-method-suffix) of `_post`

Identifies and/or transforms class method names as follows:

Before:

```c++
class FOO {
public:
  int CLASS_MEMBER();
};
```

After:

```c++
class FOO {
public:
  int pre_class_member_post();
};
```

**`ConceptCase`**

When defined, the check will ensure concept names conform to the
selected casing.

**`ConceptPrefix`**

When defined, the check will ensure concept names will add the
prefix with the given value (regardless of casing).

**`ConceptIgnoredRegexp`**

Identifier naming checks won't be enforced for concept names
matching this regular expression.

**`ConceptSuffix`**

When defined, the check will ensure concept names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ConceptCase`](#readability-identifier-naming-concept-case) of `CamelCase`
- [`ConceptPrefix`](#readability-identifier-naming-concept-prefix) of `Pre`
- [`ConceptSuffix`](#readability-identifier-naming-concept-suffix) of `Post`

Identifies and/or transforms concept names as follows:

Before:

```c++
template<typename T> concept my_concept = requires (T t) { {t++}; };
```

After:

```c++
template<typename T> concept PreMyConceptPost = requires (T t) { {t++}; };
```

**`ConstantCase`**

When defined, the check will ensure constant names conform to the
selected casing.

**`ConstantPrefix`**

When defined, the check will ensure constant names will add the
prefix with the given value (regardless of casing).

**`ConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for constant names
matching this regular expression.

**`ConstantSuffix`**

When defined, the check will ensure constant names will add the
suffix with the given value (regardless of casing).

**`ConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ConstantCase`](#readability-identifier-naming-constant-case) of `lower_case`
- [`ConstantPrefix`](#readability-identifier-naming-constant-prefix) of `pre_`
- [`ConstantSuffix`](#readability-identifier-naming-constant-suffix) of `_post`
- [`ConstantHungarianPrefix`](#readability-identifier-naming-constant-hungarian-prefix) of `On`

Identifies and/or transforms constant names as follows:

Before:

```c++
void function() { unsigned const MyConst_array[] = {1, 2, 3}; }
```

After:

```c++
void function() { unsigned const pre_myconst_array_post[] = {1, 2, 3}; }
```

**`ConstantMemberCase`**

When defined, the check will ensure constant member names conform to the
selected casing.

**`ConstantMemberPrefix`**

When defined, the check will ensure constant member names will add the
prefix with the given value (regardless of casing).

**`ConstantMemberIgnoredRegexp`**

Identifier naming checks won't be enforced for constant member names
matching this regular expression.

**`ConstantMemberSuffix`**

When defined, the check will ensure constant member names will add the
suffix with the given value (regardless of casing).

**`ConstantMemberHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ConstantMemberCase`](#readability-identifier-naming-constant-member-case) of `lower_case`
- [`ConstantMemberPrefix`](#readability-identifier-naming-constant-member-prefix) of `pre_`
- [`ConstantMemberSuffix`](#readability-identifier-naming-constant-member-suffix) of `_post`
- [`ConstantMemberHungarianPrefix`](#readability-identifier-naming-constant-member-hungarian-prefix) of `On`

Identifies and/or transforms constant member names as follows:

Before:

```c++
class Foo {
  char const MY_ConstMember_string[4] = "123";
}
```

After:

```c++
class Foo {
  char const pre_my_constmember_string_post[4] = "123";
}
```

**`ConstantParameterCase`**

When defined, the check will ensure constant parameter names conform to the
selected casing.

**`ConstantParameterPrefix`**

When defined, the check will ensure constant parameter names will add the
prefix with the given value (regardless of casing).

**`ConstantParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for constant parameter names
matching this regular expression.

**`ConstantParameterSuffix`**

When defined, the check will ensure constant parameter names will add the
suffix with the given value (regardless of casing).

**`ConstantParameterHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ConstantParameterCase`](#readability-identifier-naming-constant-parameter-case) of `lower_case`
- [`ConstantParameterPrefix`](#readability-identifier-naming-constant-parameter-prefix) of `pre_`
- [`ConstantParameterSuffix`](#readability-identifier-naming-constant-parameter-suffix) of `_post`
- [`ConstantParameterHungarianPrefix`](#readability-identifier-naming-constant-parameter-hungarian-prefix) of `On`

Identifies and/or transforms constant parameter names as follows:

Before:

```c++
void GLOBAL_FUNCTION(int PARAMETER_1, int const CONST_parameter);
```

After:

```c++
void GLOBAL_FUNCTION(int PARAMETER_1, int const pre_const_parameter_post);
```

**`ConstantPointerParameterCase`**

When defined, the check will ensure constant pointer parameter names conform to the
selected casing.

**`ConstantPointerParameterPrefix`**

When defined, the check will ensure constant pointer parameter names will add the
prefix with the given value (regardless of casing).

**`ConstantPointerParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for constant pointer parameter
names matching this regular expression.

**`ConstantPointerParameterSuffix`**

When defined, the check will ensure constant pointer parameter names will add the
suffix with the given value (regardless of casing).

**`ConstantPointerParameterHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ConstantPointerParameterCase`](#readability-identifier-naming-constant-pointer-parameter-case) of `lower_case`
- [`ConstantPointerParameterPrefix`](#readability-identifier-naming-constant-pointer-parameter-prefix) of `pre_`
- [`ConstantPointerParameterSuffix`](#readability-identifier-naming-constant-pointer-parameter-suffix) of `_post`
- [`ConstantPointerParameterHungarianPrefix`](#readability-identifier-naming-constant-pointer-parameter-hungarian-prefix) of `On`

Identifies and/or transforms constant pointer parameter names as follows:

Before:

```c++
void GLOBAL_FUNCTION(int const *CONST_parameter);
```

After:

```c++
void GLOBAL_FUNCTION(int const *pre_const_parameter_post);
```

**`ConstexprFunctionCase`**

When defined, the check will ensure constexpr function names conform to the
selected casing.

**`ConstexprFunctionPrefix`**

When defined, the check will ensure constexpr function names will add the
prefix with the given value (regardless of casing).

**`ConstexprFunctionIgnoredRegexp`**

Identifier naming checks won't be enforced for constexpr function names
matching this regular expression.

**`ConstexprFunctionSuffix`**

When defined, the check will ensure constexpr function names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ConstexprFunctionCase`](#readability-identifier-naming-constexpr-function-case) of `lower_case`
- [`ConstexprFunctionPrefix`](#readability-identifier-naming-constexpr-function-prefix) of `pre_`
- [`ConstexprFunctionSuffix`](#readability-identifier-naming-constexpr-function-suffix) of `_post`

Identifies and/or transforms constexpr function names as follows:

Before:

```c++
constexpr int CE_function() { return 3; }
```

After:

```c++
constexpr int pre_ce_function_post() { return 3; }
```

**`ConstexprMethodCase`**

When defined, the check will ensure constexpr method names conform to the
selected casing.

**`ConstexprMethodPrefix`**

When defined, the check will ensure constexpr method names will add the
prefix with the given value (regardless of casing).

**`ConstexprMethodIgnoredRegexp`**

Identifier naming checks won't be enforced for constexpr method names
matching this regular expression.

**`ConstexprMethodSuffix`**

When defined, the check will ensure constexpr method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ConstexprMethodCase`](#readability-identifier-naming-constexpr-method-case) of `lower_case`
- [`ConstexprMethodPrefix`](#readability-identifier-naming-constexpr-method-prefix) of `pre_`
- [`ConstexprMethodSuffix`](#readability-identifier-naming-constexpr-method-suffix) of `_post`

Identifies and/or transforms constexpr method names as follows:

Before:

```c++
class Foo {
public:
  constexpr int CST_expr_Method() { return 2; }
}
```

After:

```c++
class Foo {
public:
  constexpr int pre_cst_expr_method_post() { return 2; }
}
```

**`ConstexprVariableCase`**

When defined, the check will ensure constexpr variable names conform to the
selected casing.

**`ConstexprVariablePrefix`**

When defined, the check will ensure constexpr variable names will add the
prefix with the given value (regardless of casing).

**`ConstexprVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for constexpr variable names
matching this regular expression.

**`ConstexprVariableSuffix`**

When defined, the check will ensure constexpr variable names will add the
suffix with the given value (regardless of casing).

**`ConstexprVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ConstexprVariableCase`](#readability-identifier-naming-constexpr-variable-case) of `lower_case`
- [`ConstexprVariablePrefix`](#readability-identifier-naming-constexpr-variable-prefix) of `pre_`
- [`ConstexprVariableSuffix`](#readability-identifier-naming-constexpr-variable-suffix) of `_post`
- [`ConstexprVariableHungarianPrefix`](#readability-identifier-naming-constexpr-variable-hungarian-prefix) of `On`

Identifies and/or transforms constexpr variable names as follows:

Before:

```c++
constexpr int ConstExpr_variable = MyConstant;
```

After:

```c++
constexpr int pre_constexpr_variable_post = MyConstant;
```

**`EnumCase`**

When defined, the check will ensure enumeration names conform to the
selected casing.

**`EnumPrefix`**

When defined, the check will ensure enumeration names will add the
prefix with the given value (regardless of casing).

**`EnumIgnoredRegexp`**

Identifier naming checks won't be enforced for enumeration names
matching this regular expression.

**`EnumSuffix`**

When defined, the check will ensure enumeration names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`EnumCase`](#readability-identifier-naming-enum-case) of `lower_case`
- [`EnumPrefix`](#readability-identifier-naming-enum-prefix) of `pre_`
- [`EnumSuffix`](#readability-identifier-naming-enum-suffix) of `_post`

Identifies and/or transforms enumeration names as follows:

Before:

```c++
enum FOO { One, Two, Three };
```

After:

```c++
enum pre_foo_post { One, Two, Three };
```

**`EnumConstantCase`**

When defined, the check will ensure enumeration constant names conform to the
selected casing.

**`EnumConstantPrefix`**

When defined, the check will ensure enumeration constant names will add the
prefix with the given value (regardless of casing).

**`EnumConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for enumeration constant names
matching this regular expression.

**`EnumConstantSuffix`**

When defined, the check will ensure enumeration constant names will add the
suffix with the given value (regardless of casing).

**`EnumConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`EnumConstantCase`](#readability-identifier-naming-enum-constant-case) of `lower_case`
- [`EnumConstantPrefix`](#readability-identifier-naming-enum-constant-prefix) of `pre_`
- [`EnumConstantSuffix`](#readability-identifier-naming-enum-constant-suffix) of `_post`
- [`EnumConstantHungarianPrefix`](#readability-identifier-naming-enum-constant-hungarian-prefix) of `On`

Identifies and/or transforms enumeration constant names as follows:

Before:

```c++
enum FOO { One, Two, Three };
```

After:

```c++
enum FOO { pre_One_post, pre_Two_post, pre_Three_post };
```

**`FunctionCase`**

When defined, the check will ensure function names conform to the
selected casing.

**`FunctionPrefix`**

When defined, the check will ensure function names will add the
prefix with the given value (regardless of casing).

**`FunctionIgnoredRegexp`**

Identifier naming checks won't be enforced for function names
matching this regular expression.

**`FunctionSuffix`**

When defined, the check will ensure function names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`FunctionCase`](#readability-identifier-naming-function-case) of `lower_case`
- [`FunctionPrefix`](#readability-identifier-naming-function-prefix) of `pre_`
- [`FunctionSuffix`](#readability-identifier-naming-function-suffix) of `_post`

Identifies and/or transforms function names as follows:

Before:

```c++
char MY_Function_string();
```

After:

```c++
char pre_my_function_string_post();
```

**`GetConfigPerFile`**

When `true`, the check will look for the configuration for where an
identifier is declared. Useful for when included header files use a
different style.
Default is `true`.

**`GlobalConstexprVariableCase`**

When defined, the check will ensure global `constexpr` variable names
conform to the selected casing.

**`GlobalConstexprVariablePrefix`**

When defined, the check will ensure global `constexpr` variable names
will add the prefixed with the given value (regardless of casing).

**`GlobalConstexprVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for global `constexpr`
variable names matching this regular expression.

**`GlobalConstexprVariableSuffix`**

When defined, the check will ensure global `constexpr` variable names
will add the suffix with the given value (regardless of casing).

**`GlobalConstexprVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will have a
Hungarian notation prefix based on the declared type.

For example using values of:

- [`GlobalConstexprVariableCase`](#readability-identifier-naming-global-constexpr-variable-case) of `lower_case`
- [`GlobalConstexprVariablePrefix`](#readability-identifier-naming-global-constexpr-variable-prefix) of `pre_`
- [`GlobalConstexprVariableSuffix`](#readability-identifier-naming-global-constexpr-variable-suffix) of `_post`
- [`GlobalConstexprVariableHungarianPrefix`](#readability-identifier-naming-global-constexpr-variable-hungarian-prefix) of `On`

Identifies and/or transforms global `constexpr` variable names as follows:

Before:

```c++
constexpr unsigned ImportantValue = 69;
```

After:

```c++
constexpr unsigned pre_important_value_post = 69;
```

**`GlobalConstantCase`**

When defined, the check will ensure global constant names conform to the
selected casing.

**`GlobalConstantPrefix`**

When defined, the check will ensure global constant names will add the
prefix with the given value (regardless of casing).

**`GlobalConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for global constant names
matching this regular expression.

**`GlobalConstantSuffix`**

When defined, the check will ensure global constant names will add the
suffix with the given value (regardless of casing).

**`GlobalConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`GlobalConstantCase`](#readability-identifier-naming-global-constant-case) of `lower_case`
- [`GlobalConstantPrefix`](#readability-identifier-naming-global-constant-prefix) of `pre_`
- [`GlobalConstantSuffix`](#readability-identifier-naming-global-constant-suffix) of `_post`
- [`GlobalConstantHungarianPrefix`](#readability-identifier-naming-global-constant-hungarian-prefix) of `On`

Identifies and/or transforms global constant names as follows:

Before:

```c++
unsigned const MyConstGlobal_array[] = {1, 2, 3};
```

After:

```c++
unsigned const pre_myconstglobal_array_post[] = {1, 2, 3};
```

**`GlobalConstantPointerCase`**

When defined, the check will ensure global constant pointer names conform to the
selected casing.

**`GlobalConstantPointerPrefix`**

When defined, the check will ensure global constant pointer names will add the
prefix with the given value (regardless of casing).

**`GlobalConstantPointerIgnoredRegexp`**

Identifier naming checks won't be enforced for global constant pointer
names matching this regular expression.

**`GlobalConstantPointerSuffix`**

When defined, the check will ensure global constant pointer names will add the
suffix with the given value (regardless of casing).

**`GlobalConstantPointerHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`GlobalConstantPointerCase`](#readability-identifier-naming-global-constant-pointer-case) of `lower_case`
- [`GlobalConstantPointerPrefix`](#readability-identifier-naming-global-constant-pointer-prefix) of `pre_`
- [`GlobalConstantPointerSuffix`](#readability-identifier-naming-global-constant-pointer-suffix) of `_post`
- [`GlobalConstantPointerHungarianPrefix`](#readability-identifier-naming-global-constant-pointer-hungarian-prefix) of `On`

Identifies and/or transforms global constant pointer names as follows:

Before:

```c++
int *const MyConstantGlobalPointer = nullptr;
```

After:

```c++
int *const pre_myconstantglobalpointer_post = nullptr;
```

**`GlobalFunctionCase`**

When defined, the check will ensure global function names conform to the
selected casing.

**`GlobalFunctionPrefix`**

When defined, the check will ensure global function names will add the
prefix with the given value (regardless of casing).

**`GlobalFunctionIgnoredRegexp`**

Identifier naming checks won't be enforced for global function names
matching this regular expression.

**`GlobalFunctionSuffix`**

When defined, the check will ensure global function names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`GlobalFunctionCase`](#readability-identifier-naming-global-function-case) of `lower_case`
- [`GlobalFunctionPrefix`](#readability-identifier-naming-global-function-prefix) of `pre_`
- [`GlobalFunctionSuffix`](#readability-identifier-naming-global-function-suffix) of `_post`

Identifies and/or transforms global function names as follows:

Before:

```c++
void GLOBAL_FUNCTION(int PARAMETER_1, int const CONST_parameter);
```

After:

```c++
void pre_global_function_post(int PARAMETER_1, int const CONST_parameter);
```

**`GlobalPointerCase`**

When defined, the check will ensure global pointer names conform to the
selected casing.

**`GlobalPointerPrefix`**

When defined, the check will ensure global pointer names will add the
prefix with the given value (regardless of casing).

**`GlobalPointerIgnoredRegexp`**

Identifier naming checks won't be enforced for global pointer names
matching this regular expression.

**`GlobalPointerSuffix`**

When defined, the check will ensure global pointer names will add the
suffix with the given value (regardless of casing).

**`GlobalPointerHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`GlobalPointerCase`](#readability-identifier-naming-global-pointer-case) of `lower_case`
- [`GlobalPointerPrefix`](#readability-identifier-naming-global-pointer-prefix) of `pre_`
- [`GlobalPointerSuffix`](#readability-identifier-naming-global-pointer-suffix) of `_post`
- [`GlobalPointerHungarianPrefix`](#readability-identifier-naming-global-pointer-hungarian-prefix) of `On`

Identifies and/or transforms global pointer names as follows:

Before:

```c++
int *GLOBAL3;
```

After:

```c++
int *pre_global3_post;
```

**`GlobalVariableCase`**

When defined, the check will ensure global variable names conform to the
selected casing.

**`GlobalVariablePrefix`**

When defined, the check will ensure global variable names will add the
prefix with the given value (regardless of casing).

**`GlobalVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for global variable names
matching this regular expression.

**`GlobalVariableSuffix`**

When defined, the check will ensure global variable names will add the
suffix with the given value (regardless of casing).

**`GlobalVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`GlobalVariableCase`](#readability-identifier-naming-global-variable-case) of `lower_case`
- [`GlobalVariablePrefix`](#readability-identifier-naming-global-variable-prefix) of `pre_`
- [`GlobalVariableSuffix`](#readability-identifier-naming-global-variable-suffix) of `_post`
- [`GlobalVariableHungarianPrefix`](#readability-identifier-naming-global-variable-hungarian-prefix) of `On`

Identifies and/or transforms global variable names as follows:

Before:

```c++
int GLOBAL3;
```

After:

```c++
int pre_global3_post;
```

**`IgnoreMainLikeFunctions`**

When `true`, functions that have a similar signature to `main` or
`wmain` won't enforce checks on the names of their parameters.
Default is `false`.

**`InlineNamespaceCase`**

When defined, the check will ensure inline namespaces names conform to the
selected casing.

**`InlineNamespacePrefix`**

When defined, the check will ensure inline namespaces names will add the
prefix with the given value (regardless of casing).

**`InlineNamespaceIgnoredRegexp`**

Identifier naming checks won't be enforced for inline namespaces names
matching this regular expression.

**`InlineNamespaceSuffix`**

When defined, the check will ensure inline namespaces names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`InlineNamespaceCase`](#readability-identifier-naming-inline-namespace-case) of `lower_case`
- [`InlineNamespacePrefix`](#readability-identifier-naming-inline-namespace-prefix) of `pre_`
- [`InlineNamespaceSuffix`](#readability-identifier-naming-inline-namespace-suffix) of `_post`

Identifies and/or transforms inline namespaces names as follows:

Before:

```c++
namespace FOO_NS {
inline namespace InlineNamespace {
...
}
} // namespace FOO_NS
```

After:

```c++
namespace FOO_NS {
inline namespace pre_inlinenamespace_post {
...
}
} // namespace FOO_NS
```

**`LambdaCaptureCase`**

When defined, the check will ensure lambda init-capture names (e.g.
`Captured` in `[Captured = Var]`) conform to the selected casing.
A simple, non-init capture (e.g. `[Var]` or `[&Var]`) refers to the
same declaration as `Var` itself, so it keeps following whichever
naming style applies to `Var`'s own declaration instead.

**`LambdaCapturePrefix`**

When defined, the check will ensure lambda init-capture names will add
the prefix with the given value (regardless of casing).

**`LambdaCaptureIgnoredRegexp`**

Identifier naming checks won't be enforced for lambda init-capture names
matching this regular expression.

**`LambdaCaptureSuffix`**

When defined, the check will ensure lambda init-capture names will add
the suffix with the given value (regardless of casing).

**`LambdaCaptureHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`LambdaCaptureCase`](#readability-identifier-naming-lambda-capture-case) of `CamelCase`
- [`LambdaCapturePrefix`](#readability-identifier-naming-lambda-capture-prefix) of `c_`

Identifies and/or transforms lambda init-capture names as follows:

Before:

```c++
void foo() {
  int local_variable = 0;
  auto lambda = [captured_value = local_variable]() {
    return captured_value;
  };
}
```

After:

```c++
void foo() {
  int local_variable = 0;
  auto lambda = [c_CapturedValue = local_variable]() {
    return c_CapturedValue;
  };
}
```

**`LocalConstexprVariableCase`**

When defined, the check will ensure local `constexpr` variable names
conform to the selected casing.

**`LocalConstexprVariablePrefix`**

When defined, the check will ensure local `constexpr` variable names will
add the prefixed with the given value (regardless of casing).

**`LocalConstexprVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for local `constexpr` variable
names matching this regular expression.

**`LocalConstexprVariableSuffix`**

When defined, the check will ensure local `constexpr` variable names will
add the suffix with the given value (regardless of casing).

**`LocalConstexprVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will have a
Hungarian notation prefix based on the declared type.

For example using values of:

- [`LocalConstexprVariableCase`](#readability-identifier-naming-local-constexpr-variable-case) of `lower_case`
- [`LocalConstexprVariablePrefix`](#readability-identifier-naming-local-constexpr-variable-prefix) of `pre_`
- [`LocalConstexprVariableSuffix`](#readability-identifier-naming-local-constexpr-variable-suffix) of `_post`
- [`LocalConstexprVariableHungarianPrefix`](#readability-identifier-naming-local-constexpr-variable-hungarian-prefix) of `On`

Identifies and/or transforms local `constexpr` variable names as follows:

Before:

```c++
void foo() { int const local_Constexpr = 420; }
```

After:

```c++
void foo() { int const pre_local_constexpr_post = 420; }
```

**`LocalConstantCase`**

When defined, the check will ensure local constant names conform to the
selected casing.

**`LocalConstantPrefix`**

When defined, the check will ensure local constant names will add the
prefix with the given value (regardless of casing).

**`LocalConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for local constant names
matching this regular expression.

**`LocalConstantSuffix`**

When defined, the check will ensure local constant names will add the
suffix with the given value (regardless of casing).

**`LocalConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`LocalConstantCase`](#readability-identifier-naming-local-constant-case) of `lower_case`
- [`LocalConstantPrefix`](#readability-identifier-naming-local-constant-prefix) of `pre_`
- [`LocalConstantSuffix`](#readability-identifier-naming-local-constant-suffix) of `_post`
- [`LocalConstantHungarianPrefix`](#readability-identifier-naming-local-constant-hungarian-prefix) of `On`

Identifies and/or transforms local constant names as follows:

Before:

```c++
void foo() { int const local_Constant = 3; }
```

After:

```c++
void foo() { int const pre_local_constant_post = 3; }
```

**`LocalConstantPointerCase`**

When defined, the check will ensure local constant pointer names conform to the
selected casing.

**`LocalConstantPointerPrefix`**

When defined, the check will ensure local constant pointer names will add the
prefix with the given value (regardless of casing).

**`LocalConstantPointerIgnoredRegexp`**

Identifier naming checks won't be enforced for local constant pointer names
matching this regular expression.

**`LocalConstantPointerSuffix`**

When defined, the check will ensure local constant pointer names will add the
suffix with the given value (regardless of casing).

**`LocalConstantPointerHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`LocalConstantPointerCase`](#readability-identifier-naming-local-constant-pointer-case) of `lower_case`
- [`LocalConstantPointerPrefix`](#readability-identifier-naming-local-constant-pointer-prefix) of `pre_`
- [`LocalConstantPointerSuffix`](#readability-identifier-naming-local-constant-pointer-suffix) of `_post`
- [`LocalConstantPointerHungarianPrefix`](#readability-identifier-naming-local-constant-pointer-hungarian-prefix) of `On`

Identifies and/or transforms local constant pointer names as follows:

Before:

```c++
void foo() { int const *local_Constant = 3; }
```

After:

```c++
void foo() { int const *pre_local_constant_post = 3; }
```

**`LocalPointerCase`**

When defined, the check will ensure local pointer names conform to the
selected casing.

**`LocalPointerPrefix`**

When defined, the check will ensure local pointer names will add the
prefix with the given value (regardless of casing).

**`LocalPointerIgnoredRegexp`**

Identifier naming checks won't be enforced for local pointer names
matching this regular expression.

**`LocalPointerSuffix`**

When defined, the check will ensure local pointer names will add the
suffix with the given value (regardless of casing).

**`LocalPointerHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`LocalPointerCase`](#readability-identifier-naming-local-pointer-case) of `lower_case`
- [`LocalPointerPrefix`](#readability-identifier-naming-local-pointer-prefix) of `pre_`
- [`LocalPointerSuffix`](#readability-identifier-naming-local-pointer-suffix) of `_post`
- [`LocalPointerHungarianPrefix`](#readability-identifier-naming-local-pointer-hungarian-prefix) of `On`

Identifies and/or transforms local pointer names as follows:

Before:

```c++
void foo() { int *local_Constant; }
```

After:

```c++
void foo() { int *pre_local_constant_post; }
```

**`LocalVariableCase`**

When defined, the check will ensure local variable names conform to the
selected casing.

**`LocalVariablePrefix`**

When defined, the check will ensure local variable names will add the
prefix with the given value (regardless of casing).

**`LocalVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for local variable names
matching this regular expression.

For example using values of:

- [`LocalVariableCase`](#readability-identifier-naming-local-variable-case) of `CamelCase`
- [`LocalVariableIgnoredRegexp`](#readability-identifier-naming-local-variable-ignored-regexp) of `\w{1,2}`

Will exclude variables with a length less than or equal to 2 from the
camel case check applied to other variables.

**`LocalVariableSuffix`**

When defined, the check will ensure local variable names will add the
suffix with the given value (regardless of casing).

**`LocalVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`LocalVariableCase`](#readability-identifier-naming-local-variable-case) of `lower_case`
- [`LocalVariablePrefix`](#readability-identifier-naming-local-variable-prefix) of `pre_`
- [`LocalVariableSuffix`](#readability-identifier-naming-local-variable-suffix) of `_post`
- [`LocalVariableHungarianPrefix`](#readability-identifier-naming-local-variable-hungarian-prefix) of `On`

Identifies and/or transforms local variable names as follows:

Before:

```c++
void foo() { int local_Constant; }
```

After:

```c++
void foo() { int pre_local_constant_post; }
```

**`MacroDefinitionCase`**

When defined, the check will ensure macro definitions conform to the
selected casing.

**`MacroDefinitionPrefix`**

When defined, the check will ensure macro definitions will add the
prefix with the given value (regardless of casing).

**`MacroDefinitionIgnoredRegexp`**

Identifier naming checks won't be enforced for macro definitions
matching this regular expression.

**`MacroDefinitionSuffix`**

When defined, the check will ensure macro definitions will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`MacroDefinitionCase`](#readability-identifier-naming-macro-definition-case) of `lower_case`
- [`MacroDefinitionPrefix`](#readability-identifier-naming-macro-definition-prefix) of `pre_`
- [`MacroDefinitionSuffix`](#readability-identifier-naming-macro-definition-suffix) of `_post`

Identifies and/or transforms macro definitions as follows:

Before:

```c
#define MY_MacroDefinition
```

After:

```c
#define pre_my_macro_definition_post
```

Note: This will not warn on builtin macros or macros defined on the
command line using the `-D` flag.

**`MemberCase`**

When defined, the check will ensure member names conform to the
selected casing.

**`MemberPrefix`**

When defined, the check will ensure member names will add the
prefix with the given value (regardless of casing).

**`MemberIgnoredRegexp`**

Identifier naming checks won't be enforced for member names
matching this regular expression.

**`MemberSuffix`**

When defined, the check will ensure member names will add the
suffix with the given value (regardless of casing).

**`MemberHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`MemberCase`](#readability-identifier-naming-member-case) of `lower_case`
- [`MemberPrefix`](#readability-identifier-naming-member-prefix) of `pre_`
- [`MemberSuffix`](#readability-identifier-naming-member-suffix) of `_post`
- [`MemberHungarianPrefix`](#readability-identifier-naming-member-hungarian-prefix) of `On`

Identifies and/or transforms member names as follows:

Before:

```c++
class Foo {
  char MY_ConstMember_string[4];
}
```

After:

```c++
class Foo {
  char pre_my_constmember_string_post[4];
}
```

**`MethodCase`**

When defined, the check will ensure method names conform to the
selected casing.

**`MethodPrefix`**

When defined, the check will ensure method names will add the
prefix with the given value (regardless of casing).

**`MethodIgnoredRegexp`**

Identifier naming checks won't be enforced for method names
matching this regular expression.

**`MethodSuffix`**

When defined, the check will ensure method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`MethodCase`](#readability-identifier-naming-method-case) of `lower_case`
- [`MethodPrefix`](#readability-identifier-naming-method-prefix) of `pre_`
- [`MethodSuffix`](#readability-identifier-naming-method-suffix) of `_post`

Identifies and/or transforms method names as follows:

Before:

```c++
class Foo {
  char MY_Method_string();
}
```

After:

```c++
class Foo {
  char pre_my_method_string_post();
}
```

**`NamespaceCase`**

When defined, the check will ensure namespace names conform to the
selected casing.

**`NamespacePrefix`**

When defined, the check will ensure namespace names will add the
prefix with the given value (regardless of casing).

**`NamespaceIgnoredRegexp`**

Identifier naming checks won't be enforced for namespace names
matching this regular expression.

**`NamespaceSuffix`**

When defined, the check will ensure namespace names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`NamespaceCase`](#readability-identifier-naming-namespace-case) of `lower_case`
- [`NamespacePrefix`](#readability-identifier-naming-namespace-prefix) of `pre_`
- [`NamespaceSuffix`](#readability-identifier-naming-namespace-suffix) of `_post`

Identifies and/or transforms namespace names as follows:

Before:

```c++
namespace FOO_NS {
...
}
```

After:

```c++
namespace pre_foo_ns_post {
...
}
```

**`ParameterCase`**

When defined, the check will ensure parameter names conform to the
selected casing.

**`ParameterPrefix`**

When defined, the check will ensure parameter names will add the
prefix with the given value (regardless of casing).

**`ParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for parameter names
matching this regular expression.

**`ParameterSuffix`**

When defined, the check will ensure parameter names will add the
suffix with the given value (regardless of casing).

**`ParameterHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ParameterCase`](#readability-identifier-naming-parameter-case) of `lower_case`
- [`ParameterPrefix`](#readability-identifier-naming-parameter-prefix) of `pre_`
- [`ParameterSuffix`](#readability-identifier-naming-parameter-suffix) of `_post`
- [`ParameterHungarianPrefix`](#readability-identifier-naming-parameter-hungarian-prefix) of `On`

Identifies and/or transforms parameter names as follows:

Before:

```c++
void GLOBAL_FUNCTION(int PARAMETER_1, int const CONST_parameter);
```

After:

```c++
void GLOBAL_FUNCTION(int pre_parameter_post, int const CONST_parameter);
```

**`ParameterPackCase`**

When defined, the check will ensure parameter pack names conform to the
selected casing.

**`ParameterPackPrefix`**

When defined, the check will ensure parameter pack names will add the
prefix with the given value (regardless of casing).

**`ParameterPackIgnoredRegexp`**

Identifier naming checks won't be enforced for parameter pack names
matching this regular expression.

**`ParameterPackSuffix`**

When defined, the check will ensure parameter pack names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ParameterPackCase`](#readability-identifier-naming-parameter-pack-case) of `lower_case`
- [`ParameterPackPrefix`](#readability-identifier-naming-parameter-pack-prefix) of `pre_`
- [`ParameterPackSuffix`](#readability-identifier-naming-parameter-pack-suffix) of `_post`

Identifies and/or transforms parameter pack names as follows:

Before:

```c++
template <typename... TYPE_parameters> {
  void FUNCTION(int... TYPE_parameters);
}
```

After:

```c++
template <typename... TYPE_parameters> {
  void FUNCTION(int... pre_type_parameters_post);
}
```

**`PointerParameterCase`**

When defined, the check will ensure pointer parameter names conform to the
selected casing.

**`PointerParameterPrefix`**

When defined, the check will ensure pointer parameter names will add the
prefix with the given value (regardless of casing).

**`PointerParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for pointer parameter names
matching this regular expression.

**`PointerParameterSuffix`**

When defined, the check will ensure pointer parameter names will add the
suffix with the given value (regardless of casing).

**`PointerParameterHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`PointerParameterCase`](#readability-identifier-naming-pointer-parameter-case) of `lower_case`
- [`PointerParameterPrefix`](#readability-identifier-naming-pointer-parameter-prefix) of `pre_`
- [`PointerParameterSuffix`](#readability-identifier-naming-pointer-parameter-suffix) of `_post`
- [`PointerParameterHungarianPrefix`](#readability-identifier-naming-pointer-parameter-hungarian-prefix) of `On`

Identifies and/or transforms pointer parameter names as follows:

Before:

```c++
void FUNCTION(int *PARAMETER);
```

After:

```c++
void FUNCTION(int *pre_parameter_post);
```

**`PrivateMemberCase`**

When defined, the check will ensure private member names conform to the
selected casing.

**`PrivateMemberPrefix`**

When defined, the check will ensure private member names will add the
prefix with the given value (regardless of casing).

**`PrivateMemberIgnoredRegexp`**

Identifier naming checks won't be enforced for private member names
matching this regular expression.

**`PrivateMemberSuffix`**

When defined, the check will ensure private member names will add the
suffix with the given value (regardless of casing).

**`PrivateMemberHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`PrivateMemberCase`](#readability-identifier-naming-private-member-case) of `lower_case`
- [`PrivateMemberPrefix`](#readability-identifier-naming-private-member-prefix) of `pre_`
- [`PrivateMemberSuffix`](#readability-identifier-naming-private-member-suffix) of `_post`
- [`PrivateMemberHungarianPrefix`](#readability-identifier-naming-private-member-hungarian-prefix) of `On`

Identifies and/or transforms private member names as follows:

Before:

```c++
class Foo {
private:
  int Member_Variable;
}
```

After:

```c++
class Foo {
private:
  int pre_member_variable_post;
}
```

**`PrivateMethodCase`**

When defined, the check will ensure private method names conform to the
selected casing.

**`PrivateMethodPrefix`**

When defined, the check will ensure private method names will add the
prefix with the given value (regardless of casing).

**`PrivateMethodIgnoredRegexp`**

Identifier naming checks won't be enforced for private method names
matching this regular expression.

**`PrivateMethodSuffix`**

When defined, the check will ensure private method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`PrivateMethodCase`](#readability-identifier-naming-private-method-case) of `lower_case`
- [`PrivateMethodPrefix`](#readability-identifier-naming-private-method-prefix) of `pre_`
- [`PrivateMethodSuffix`](#readability-identifier-naming-private-method-suffix) of `_post`

Identifies and/or transforms private method names as follows:

Before:

```c++
class Foo {
private:
  int Member_Method();
}
```

After:

```c++
class Foo {
private:
  int pre_member_method_post();
}
```

**`ProtectedMemberCase`**

When defined, the check will ensure protected member names conform to the
selected casing.

**`ProtectedMemberPrefix`**

When defined, the check will ensure protected member names will add the
prefix with the given value (regardless of casing).

**`ProtectedMemberIgnoredRegexp`**

Identifier naming checks won't be enforced for protected member names
matching this regular expression.

**`ProtectedMemberSuffix`**

When defined, the check will ensure protected member names will add the
suffix with the given value (regardless of casing).

**`ProtectedMemberHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ProtectedMemberCase`](#readability-identifier-naming-protected-member-case) of `lower_case`
- [`ProtectedMemberPrefix`](#readability-identifier-naming-protected-member-prefix) of `pre_`
- [`ProtectedMemberSuffix`](#readability-identifier-naming-protected-member-suffix) of `_post`
- [`ProtectedMemberHungarianPrefix`](#readability-identifier-naming-protected-member-hungarian-prefix) of `On`

Identifies and/or transforms protected member names as follows:

Before:

```c++
class Foo {
protected:
  int Member_Variable;
}
```

After:

```c++
class Foo {
protected:
  int pre_member_variable_post;
}
```

**`ProtectedMethodCase`**

When defined, the check will ensure protected method names conform to the
selected casing.

**`ProtectedMethodPrefix`**

When defined, the check will ensure protected method names will add the
prefix with the given value (regardless of casing).

**`ProtectedMethodIgnoredRegexp`**

Identifier naming checks won't be enforced for protected method names
matching this regular expression.

**`ProtectedMethodSuffix`**

When defined, the check will ensure protected method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ProtectedMethodCase`](#readability-identifier-naming-protected-method-case) of `lower_case`
- [`ProtectedMethodPrefix`](#readability-identifier-naming-protected-method-prefix) of `pre_`
- [`ProtectedMethodSuffix`](#readability-identifier-naming-protected-method-suffix) of `_post`

Identifies and/or transforms protect method names as follows:

Before:

```c++
class Foo {
protected:
  int Member_Method();
}
```

After:

```c++
class Foo {
protected:
  int pre_member_method_post();
}
```

**`PublicMemberCase`**

When defined, the check will ensure public member names conform to the
selected casing.

**`PublicMemberPrefix`**

When defined, the check will ensure public member names will add the
prefix with the given value (regardless of casing).

**`PublicMemberIgnoredRegexp`**

Identifier naming checks won't be enforced for public member names
matching this regular expression.

**`PublicMemberSuffix`**

When defined, the check will ensure public member names will add the
suffix with the given value (regardless of casing).

**`PublicMemberHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`PublicMemberCase`](#readability-identifier-naming-public-member-case) of `lower_case`
- [`PublicMemberPrefix`](#readability-identifier-naming-public-member-prefix) of `pre_`
- [`PublicMemberSuffix`](#readability-identifier-naming-public-member-suffix) of `_post`
- [`PublicMemberHungarianPrefix`](#readability-identifier-naming-public-member-hungarian-prefix) of `On`

Identifies and/or transforms public member names as follows:

Before:

```c++
class Foo {
public:
  int Member_Variable;
}
```

After:

```c++
class Foo {
public:
  int pre_member_variable_post;
}
```

**`PublicMethodCase`**

When defined, the check will ensure public method names conform to the
selected casing.

**`PublicMethodPrefix`**

When defined, the check will ensure public method names will add the
prefix with the given value (regardless of casing).

**`PublicMethodIgnoredRegexp`**

Identifier naming checks won't be enforced for public method names
matching this regular expression.

**`PublicMethodSuffix`**

When defined, the check will ensure public method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`PublicMethodCase`](#readability-identifier-naming-public-method-case) of `lower_case`
- [`PublicMethodPrefix`](#readability-identifier-naming-public-method-prefix) of `pre_`
- [`PublicMethodSuffix`](#readability-identifier-naming-public-method-suffix) of `_post`

Identifies and/or transforms public method names as follows:

Before:

```c++
class Foo {
public:
  int Member_Method();
}
```

After:

```c++
class Foo {
public:
  int pre_member_method_post();
}
```

**`ScopedEnumConstantCase`**

When defined, the check will ensure scoped enum constant names conform to
the selected casing.

**`ScopedEnumConstantPrefix`**

When defined, the check will ensure scoped enum constant names will add the
prefix with the given value (regardless of casing).

**`ScopedEnumConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for scoped enum constant names
matching this regular expression.

**`ScopedEnumConstantSuffix`**

When defined, the check will ensure scoped enum constant names will add the
suffix with the given value (regardless of casing).

**`ScopedEnumConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`ScopedEnumConstantCase`](#readability-identifier-naming-scoped-enum-constant-case) of `lower_case`
- [`ScopedEnumConstantPrefix`](#readability-identifier-naming-scoped-enum-constant-prefix) of `pre_`
- [`ScopedEnumConstantSuffix`](#readability-identifier-naming-scoped-enum-constant-suffix) of `_post`
- [`ScopedEnumConstantHungarianPrefix`](#readability-identifier-naming-scoped-enum-constant-hungarian-prefix) of `On`

Identifies and/or transforms enumeration constant names as follows:

Before:

```c++
enum class FOO { One, Two, Three };
```

After:

```c++
enum class FOO { pre_One_post, pre_Two_post, pre_Three_post };
```

**`StaticConstexprVariableCase`**

When defined, the check will ensure static `constexpr` variable names
conform to the selected casing.

**`StaticConstexprVariablePrefix`**

When defined, the check will ensure static `constexpr` variable names
will add the prefixed with the given value (regardless of casing).

**`StaticConstexprVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for static `constexpr`
variable names matching this regular expression.

**`StaticConstexprVariableSuffix`**

When defined, the check will ensure static `constexpr` variable names
will add the suffix with the given value (regardless of casing).

**`StaticConstexprVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will have a
Hungarian notation prefix based on the declared type.

For example using values of:

- [`StaticConstexprVariableCase`](#readability-identifier-naming-static-constexpr-variable-case) of `lower_case`
- [`StaticConstexprVariablePrefix`](#readability-identifier-naming-static-constexpr-variable-prefix) of `pre_`
- [`StaticConstexprVariableSuffix`](#readability-identifier-naming-static-constexpr-variable-suffix) of `_post`
- [`StaticConstexprVariableHungarianPrefix`](#readability-identifier-naming-static-constexpr-variable-hungarian-prefix) of `On`

Identifies and/or transforms static `constexpr` variable names as follows:

Before:

```c++
static unsigned constexpr MyConstexprStatic_array[] = {1, 2, 3};
```

After:

```c++
static unsigned constexpr pre_my_constexpr_static_array_post[] = {1, 2, 3};
```

**`StaticConstantCase`**

When defined, the check will ensure static constant names conform to the
selected casing.

**`StaticConstantPrefix`**

When defined, the check will ensure static constant names will add the
prefix with the given value (regardless of casing).

**`StaticConstantIgnoredRegexp`**

Identifier naming checks won't be enforced for static constant names
matching this regular expression.

**`StaticConstantSuffix`**

When defined, the check will ensure static constant names will add the
suffix with the given value (regardless of casing).

**`StaticConstantHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`StaticConstantCase`](#readability-identifier-naming-static-constant-case) of `lower_case`
- [`StaticConstantPrefix`](#readability-identifier-naming-static-constant-prefix) of `pre_`
- [`StaticConstantSuffix`](#readability-identifier-naming-static-constant-suffix) of `_post`
- [`StaticConstantHungarianPrefix`](#readability-identifier-naming-static-constant-hungarian-prefix) of `On`

Identifies and/or transforms static constant names as follows:

Before:

```c++
static unsigned const MyConstStatic_array[] = {1, 2, 3};
```

After:

```c++
static unsigned const pre_myconststatic_array_post[] = {1, 2, 3};
```

**`StaticVariableCase`**

When defined, the check will ensure static variable names conform to the
selected casing.

**`StaticVariablePrefix`**

When defined, the check will ensure static variable names will add the
prefix with the given value (regardless of casing).

**`StaticVariableIgnoredRegexp`**

Identifier naming checks won't be enforced for static variable names
matching this regular expression.

**`StaticVariableSuffix`**

When defined, the check will ensure static variable names will add the
suffix with the given value (regardless of casing).

**`StaticVariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`StaticVariableCase`](#readability-identifier-naming-static-variable-case) of `lower_case`
- [`StaticVariablePrefix`](#readability-identifier-naming-static-variable-prefix) of `pre_`
- [`StaticVariableSuffix`](#readability-identifier-naming-static-variable-suffix) of `_post`
- [`StaticVariableHungarianPrefix`](#readability-identifier-naming-static-variable-hungarian-prefix) of `On`

Identifies and/or transforms static variable names as follows:

Before:

```c++
static unsigned MyStatic_array[] = {1, 2, 3};
```

After:

```c++
static unsigned pre_mystatic_array_post[] = {1, 2, 3};
```

**`StructCase`**

When defined, the check will ensure struct names conform to the
selected casing.

**`StructPrefix`**

When defined, the check will ensure struct names will add the
prefix with the given value (regardless of casing).

**`StructIgnoredRegexp`**

Identifier naming checks won't be enforced for struct names
matching this regular expression.

**`StructSuffix`**

When defined, the check will ensure struct names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`StructCase`](#readability-identifier-naming-struct-case) of `lower_case`
- [`StructPrefix`](#readability-identifier-naming-struct-prefix) of `pre_`
- [`StructSuffix`](#readability-identifier-naming-struct-suffix) of `_post`

Identifies and/or transforms struct names as follows:

Before:

```c++
struct FOO {
  FOO();
  ~FOO();
};
```

After:

```c++
struct pre_foo_post {
  pre_foo_post();
  ~pre_foo_post();
};
```

**`TemplateParameterCase`**

When defined, the check will ensure template parameter names conform to the
selected casing.

**`TemplateParameterPrefix`**

When defined, the check will ensure template parameter names will add the
prefix with the given value (regardless of casing).

**`TemplateParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for template parameter names
matching this regular expression.

**`TemplateParameterSuffix`**

When defined, the check will ensure template parameter names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`TemplateParameterCase`](#readability-identifier-naming-template-parameter-case) of `lower_case`
- [`TemplateParameterPrefix`](#readability-identifier-naming-template-parameter-prefix) of `pre_`
- [`TemplateParameterSuffix`](#readability-identifier-naming-template-parameter-suffix) of `_post`

Identifies and/or transforms template parameter names as follows:

Before:

```c++
template <typename T> class Foo {};
```

After:

```c++
template <typename pre_t_post> class Foo {};
```

**`TemplateTemplateParameterCase`**

When defined, the check will ensure template template parameter names conform to the
selected casing.

**`TemplateTemplateParameterPrefix`**

When defined, the check will ensure template template parameter names will add the
prefix with the given value (regardless of casing).

**`TemplateTemplateParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for template template parameter
names matching this regular expression.

**`TemplateTemplateParameterSuffix`**

When defined, the check will ensure template template parameter names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`TemplateTemplateParameterCase`](#readability-identifier-naming-template-template-parameter-case) of `lower_case`
- [`TemplateTemplateParameterPrefix`](#readability-identifier-naming-template-template-parameter-prefix) of `pre_`
- [`TemplateTemplateParameterSuffix`](#readability-identifier-naming-template-template-parameter-suffix) of `_post`

Identifies and/or transforms template template parameter names as follows:

Before:

```c++
template <template <typename> class TPL_parameter, int COUNT_params,
          typename... TYPE_parameters>
```

After:

```c++
template <template <typename> class pre_tpl_parameter_post, int COUNT_params,
          typename... TYPE_parameters>
```

**`TypeAliasCase`**

When defined, the check will ensure type alias names conform to the
selected casing.

**`TypeAliasPrefix`**

When defined, the check will ensure type alias names will add the
prefix with the given value (regardless of casing).

**`TypeAliasIgnoredRegexp`**

Identifier naming checks won't be enforced for type alias names
matching this regular expression.

**`TypeAliasSuffix`**

When defined, the check will ensure type alias names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`TypeAliasCase`](#readability-identifier-naming-type-alias-case) of `lower_case`
- [`TypeAliasPrefix`](#readability-identifier-naming-type-alias-prefix) of `pre_`
- [`TypeAliasSuffix`](#readability-identifier-naming-type-alias-suffix) of `_post`

Identifies and/or transforms type alias names as follows:

Before:

```c++
using MY_STRUCT_TYPE = my_structure;
```

After:

```c++
using pre_my_struct_type_post = my_structure;
```

**`TypedefCase`**

When defined, the check will ensure typedef names conform to the
selected casing.

**`TypedefPrefix`**

When defined, the check will ensure typedef names will add the
prefix with the given value (regardless of casing).

**`TypedefIgnoredRegexp`**

Identifier naming checks won't be enforced for typedef names
matching this regular expression.

**`TypedefSuffix`**

When defined, the check will ensure typedef names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`TypedefCase`](#readability-identifier-naming-typedef-case) of `lower_case`
- [`TypedefPrefix`](#readability-identifier-naming-typedef-prefix) of `pre_`
- [`TypedefSuffix`](#readability-identifier-naming-typedef-suffix) of `_post`

Identifies and/or transforms typedef names as follows:

Before:

```c++
typedef int MYINT;
```

After:

```c++
typedef int pre_myint_post;
```

**`TypedefInheritAnonTagConfig`**

When `true`, a typedef or type alias that provides the only name of
an otherwise unnamed tag, as in `typedef enum {} MyEnum;`, is checked
against the naming style configured for the kind of that tag
(`AbstractClass`, `Class`, `Enum`, `Struct` or `Union`, i.e.
[`EnumCase`](#readability-identifier-naming-enum-case), [`EnumPrefix`](#readability-identifier-naming-enum-prefix), [`EnumSuffix`](#readability-identifier-naming-enum-suffix) and
[`EnumIgnoredRegexp`](#readability-identifier-naming-enum-ignored-regexp) for an enum) rather than against the typedef
or type alias style. If that kind configures no case, prefix or suffix,
the typedef or type alias style still applies. Typedefs of named tags, of
other typedefs and of non-tag types are not affected. Default is `false`.

For example using values of:

- [`TypedefInheritAnonTagConfig`](#readability-identifier-naming-typedef-inherit-anon-tag-config) of `true`
- [`EnumCase`](#readability-identifier-naming-enum-case) of `CamelCase`
- [`TypedefCase`](#readability-identifier-naming-typedef-case) of `lower_case`

Identifies and/or transforms names as follows:

Before:

```c++
typedef enum { VAL } my_enum;        // The typedef names the enum.
typedef enum Kind { VAL2 } my_kind;  // Kind names the enum.
```

After:

```c++
typedef enum { VAL } MyEnum;
typedef enum Kind { VAL2 } my_kind;
```

**`TypeTemplateParameterCase`**

When defined, the check will ensure type template parameter names conform to the
selected casing.

**`TypeTemplateParameterPrefix`**

When defined, the check will ensure type template parameter names will add the
prefix with the given value (regardless of casing).

**`TypeTemplateParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for type template names
matching this regular expression.

**`TypeTemplateParameterSuffix`**

When defined, the check will ensure type template parameter names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`TypeTemplateParameterCase`](#readability-identifier-naming-type-template-parameter-case) of `lower_case`
- [`TypeTemplateParameterPrefix`](#readability-identifier-naming-type-template-parameter-prefix) of `pre_`
- [`TypeTemplateParameterSuffix`](#readability-identifier-naming-type-template-parameter-suffix) of `_post`

Identifies and/or transforms type template parameter names as follows:

Before:

```c++
template <template <typename> class TPL_parameter, int COUNT_params,
          typename... TYPE_parameters>
```

After:

```c++
template <template <typename> class TPL_parameter, int COUNT_params,
          typename... pre_type_parameters_post>
```

**`UnionCase`**

When defined, the check will ensure union names conform to the
selected casing.

**`UnionPrefix`**

When defined, the check will ensure union names will add the
prefix with the given value (regardless of casing).

**`UnionIgnoredRegexp`**

Identifier naming checks won't be enforced for union names
matching this regular expression.

**`UnionSuffix`**

When defined, the check will ensure union names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`UnionCase`](#readability-identifier-naming-union-case) of `lower_case`
- [`UnionPrefix`](#readability-identifier-naming-union-prefix) of `pre_`
- [`UnionSuffix`](#readability-identifier-naming-union-suffix) of `_post`

Identifies and/or transforms union names as follows:

Before:

```c++
union FOO {
  int a;
  char b;
};
```

After:

```c++
union pre_foo_post {
  int a;
  char b;
};
```

**`ValueTemplateParameterCase`**

When defined, the check will ensure value template parameter names conform to the
selected casing.

**`ValueTemplateParameterPrefix`**

When defined, the check will ensure value template parameter names will add the
prefix with the given value (regardless of casing).

**`ValueTemplateParameterIgnoredRegexp`**

Identifier naming checks won't be enforced for value template parameter
names matching this regular expression.

**`ValueTemplateParameterSuffix`**

When defined, the check will ensure value template parameter names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`ValueTemplateParameterCase`](#readability-identifier-naming-value-template-parameter-case) of `lower_case`
- [`ValueTemplateParameterPrefix`](#readability-identifier-naming-value-template-parameter-prefix) of `pre_`
- [`ValueTemplateParameterSuffix`](#readability-identifier-naming-value-template-parameter-suffix) of `_post`

Identifies and/or transforms value template parameter names as follows:

Before:

```c++
template <template <typename> class TPL_parameter, int COUNT_params,
          typename... TYPE_parameters>
```

After:

```c++
template <template <typename> class TPL_parameter, int pre_count_params_post,
          typename... TYPE_parameters>
```

**`VariableCase`**

When defined, the check will ensure variable names conform to the
selected casing.

**`VariablePrefix`**

When defined, the check will ensure variable names will add the
prefix with the given value (regardless of casing).

**`VariableIgnoredRegexp`**

Identifier naming checks won't be enforced for variable names
matching this regular expression.

**`VariableSuffix`**

When defined, the check will ensure variable names will add the
suffix with the given value (regardless of casing).

**`VariableHungarianPrefix`**

When enabled, the check ensures that the declared identifier will
have a Hungarian notation prefix based on the declared type.

For example using values of:

- [`VariableCase`](#readability-identifier-naming-variable-case) of `lower_case`
- [`VariablePrefix`](#readability-identifier-naming-variable-prefix) of `pre_`
- [`VariableSuffix`](#readability-identifier-naming-variable-suffix) of `_post`
- [`VariableHungarianPrefix`](#readability-identifier-naming-variable-hungarian-prefix) of `On`

Identifies and/or transforms variable names as follows:

Before:

```c++
unsigned MyVariable;
```

After:

```c++
unsigned pre_myvariable_post;
```

**`VirtualMethodCase`**

When defined, the check will ensure virtual method names conform to the
selected casing.

**`VirtualMethodPrefix`**

When defined, the check will ensure virtual method names will add the
prefix with the given value (regardless of casing).

**`VirtualMethodIgnoredRegexp`**

Identifier naming checks won't be enforced for virtual method names
matching this regular expression.

**`VirtualMethodSuffix`**

When defined, the check will ensure virtual method names will add the
suffix with the given value (regardless of casing).

For example using values of:

- [`VirtualMethodCase`](#readability-identifier-naming-virtual-method-case) of `lower_case`
- [`VirtualMethodPrefix`](#readability-identifier-naming-virtual-method-prefix) of `pre_`
- [`VirtualMethodSuffix`](#readability-identifier-naming-virtual-method-suffix) of `_post`

Identifies and/or transforms virtual method names as follows:

Before:

```c++
class Foo {
public:
  virtual int MemberFunction();
}
```

After:

```c++
class Foo {
public:
  virtual int pre_member_function_post();
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/identifier-naming.html. Licence: Apache-2.0 with LLVM exceptions.

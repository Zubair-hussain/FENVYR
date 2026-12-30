# readability-identifier-naming

Checks for identifiers naming style mismatch.

This check will try to enforce coding guidelines on the identifiers naming. It
supports one of the following casing types and tries to convert from one to
another if a mismatch is detected

Casing types include:

- `lower_case`
- `UPPER_CASE`
- `camelBack`
- `CamelCase`
- `camel_Snake_Back`
- `Camel_Snake_Case`
- `aNy_CasE`
- `Leading_upper_snake_case`

It also supports a fixed prefix and suffix that will be prepended or appended
to the identifiers, regardless of the casing.

Many configuration options are available, in order to be able to create
different rules for different kinds of identifiers. In general, the rules are
falling back to a more generic rule if the specific case is not configured.

The naming of virtual methods is reported where they occur in the base class,
but not where they are overridden, as it can't be fixed locally there.
This also applies for pseudo-override patterns like CRTP.

`Leading_upper_snake_case` is a naming convention where the first word is
capitalized followed by lower case word(s) separated by underscore(s) '\_'.
Examples include: `Cap_snake_case`, `Cobra_case`, `Foo_bar_baz`,
and `Master_copy_8gb`.

Hungarian notation can be customized using different *HungarianPrefix*
settings. The options and their corresponding values are:

- `Off` - the default setting
- `On` - example: `int iVariable`
- `LowerCase` - example: `int i_Variable`
- `CamelCase` - example: `int IVariable`

The check only enforces style on kinds of identifiers which have been
configured, so an empty config effectively disables it.
The [`DefaultCase`](#readability-identifier-naming-default-case) option can be used to enforce style on all kinds of
identifiers, then optionally overriden for specific kinds which are desired
with a different case.

For example using values of:

- [`DefaultCase`](#readability-identifier-naming-default-case) of `lower_case`
- [`MacroDefinitionCase`](#readability-identifier-naming-macro-definition-case) of `UPPER_CASE`
- [`TemplateParameterCase`](#readability-identifier-naming-template-parameter-case) of `CamelCase`

Identifies and transforms names as follows:

Before:

```c++
#define macroDefinition
template <typename typenameParameter>
int functionDeclaration(typenameParameter paramVal, int paramCount);
```

After:

```c++
#define MACRO_DEFINITION
template <typename TypenameParameter>
int function_declarations(TypenameParameter param_val, int param_count);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/identifier-naming.html. Licence: Apache-2.0 with LLVM exceptions.

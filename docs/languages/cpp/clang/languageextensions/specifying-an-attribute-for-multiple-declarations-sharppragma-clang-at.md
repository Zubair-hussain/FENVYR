# Clang Language Extensions: Specifying an attribute for multiple declarations (#pragma clang attribute)

The `#pragma clang attribute` directive can be used to apply an attribute to
multiple declarations. The `#pragma clang attribute push` variation of the
directive pushes a new "scope" of `#pragma clang attribute` that attributes
can be added to. The `#pragma clang attribute (...)` variation adds an
attribute to that scope, and the `#pragma clang attribute pop` variation pops
the scope. You can also use `#pragma clang attribute push (...)`, which is a
shorthand for when you want to add one attribute to a new scope. Multiple push
directives can be nested inside each other.

The attributes that are used in the `#pragma clang attribute` directives
can be written using the GNU-style syntax:

```c++
#pragma clang attribute push (__attribute__((annotate("custom"))), apply_to = function)

void function(); // The function now has the annotate("custom") attribute

#pragma clang attribute pop
```

The attributes can also be written using the C++11 style syntax:

```c++
#pragma clang attribute push ([[noreturn]], apply_to = function)

void function(); // The function now has the [[noreturn]] attribute

#pragma clang attribute pop
```

The `__declspec` style syntax is also supported:

```c++
#pragma clang attribute push (__declspec(dllexport), apply_to = function)

void function(); // The function now has the __declspec(dllexport) attribute

#pragma clang attribute pop
```

A single push directive can contain multiple attributes, however,
only one syntax style can be used within a single directive:

```c++
#pragma clang attribute push ([[noreturn, noinline]], apply_to = function)

void function1(); // The function now has the [[noreturn]] and [[noinline]] attributes

#pragma clang attribute pop

#pragma clang attribute push (__attribute((noreturn, noinline)), apply_to = function)

void function2(); // The function now has the __attribute((noreturn)) and __attribute((noinline)) attributes

#pragma clang attribute pop
```

Because multiple push directives can be nested, if you're writing a macro that
expands to `_Pragma("clang attribute")` it's good hygiene (though not
required) to add a namespace to your push/pop directives. A pop directive with a
namespace will pop the innermost push that has that same namespace. This will
ensure that another macro's `pop` won't inadvertently pop your attribute. Note
that an `pop` without a namespace will pop the innermost `push` without a
namespace. `push`es with a namespace can only be popped by `pop` with the
same namespace. For instance:

```c++
#define ASSUME_NORETURN_BEGIN _Pragma("clang attribute AssumeNoreturn.push ([[noreturn]], apply_to = function)")
#define ASSUME_NORETURN_END   _Pragma("clang attribute AssumeNoreturn.pop")

#define ASSUME_UNAVAILABLE_BEGIN _Pragma("clang attribute Unavailable.push (__attribute__((unavailable)), apply_to=function)")
#define ASSUME_UNAVAILABLE_END   _Pragma("clang attribute Unavailable.pop")

ASSUME_NORETURN_BEGIN
ASSUME_UNAVAILABLE_BEGIN
void function(); // function has [[noreturn]] and __attribute__((unavailable))
ASSUME_NORETURN_END
void other_function(); // function has __attribute__((unavailable))
ASSUME_UNAVAILABLE_END
```

Without the namespaces on the macros, `other_function` will be annotated with
`[[noreturn]]` instead of `__attribute__((unavailable))`. This may seem like
a contrived example, but its very possible for this kind of situation to appear
in real code if the pragmas are spread out across a large file. You can test if
your version of clang supports namespaces on `#pragma clang attribute` with
`__has_extension(pragma_clang_attribute_namespaces)`.

### Subject Match Rules

The set of declarations that receive a single attribute from the attribute stack
depends on the subject match rules that were specified in the pragma. Subject
match rules are specified after the attribute. The compiler expects an
identifier that corresponds to the subject set specifier. The `apply_to`
specifier is currently the only supported subject set specifier. It allows you
to specify match rules that form a subset of the attribute's allowed subject
set, i.e., the compiler doesn't require all of the attribute's subjects. For
example, an attribute like `[[nodiscard]]` whose subject set includes
`enum`, `record` and `hasType(functionType)`, requires the presence of at
least one of these rules after `apply_to`:

```c++
#pragma clang attribute push([[nodiscard]], apply_to = enum)

enum Enum1 { A1, B1 }; // The enum will receive [[nodiscard]]

struct Record1 { }; // The struct will *not* receive [[nodiscard]]

#pragma clang attribute pop

#pragma clang attribute push([[nodiscard]], apply_to = any(record, enum))

enum Enum2 { A2, B2 }; // The enum will receive [[nodiscard]]

struct Record2 { }; // The struct *will* receive [[nodiscard]]

#pragma clang attribute pop

// This is an error, since [[nodiscard]] can't be applied to namespaces:
#pragma clang attribute push([[nodiscard]], apply_to = any(record, namespace))

#pragma clang attribute pop
```

Multiple match rules can be specified using the `any` match rule, as shown
in the example above. The `any` rule applies attributes to all declarations
that are matched by at least one of the rules in the `any`. It doesn't nest
and can't be used inside the other match rules. Redundant match rules or rules
that conflict with one another should not be used inside of `any`. Failing to
specify a rule within the `any` rule results in an error.

Clang supports the following match rules:

- `function`: Can be used to apply attributes to functions. This includes C++
  member functions, static functions, operators, and constructors/destructors.
- `function(is_member)`: Can be used to apply attributes to C++ member
  functions. This includes members like static functions, operators, and
  constructors/destructors.
- `hasType(functionType)`: Can be used to apply attributes to functions, C++
  member functions, and variables/fields whose type is a function pointer. It
  does not apply attributes to Objective-C methods or blocks.
- `type_alias`: Can be used to apply attributes to `typedef` declarations
  and C++11 type aliases.
- `record`: Can be used to apply attributes to `struct`, `class`, and
  `union` declarations.
- `record(unless(is_union))`: Can be used to apply attributes only to
  `struct` and `class` declarations.
- `enum`: Can be used to apply attributes to enumeration declarations.
- `enum_constant`: Can be used to apply attributes to enumerators.
- `variable`: Can be used to apply attributes to variables, including
  local variables, parameters, global variables, and static member variables.
  It does not apply attributes to instance member variables or Objective-C
  ivars.
- `variable(is_thread_local)`: Can be used to apply attributes to thread-local
  variables only.
- `variable(is_global)`: Can be used to apply attributes to global variables
  only.
- `variable(is_local)`: Can be used to apply attributes to local variables
  only.
- `variable(is_parameter)`: Can be used to apply attributes to parameters
  only.
- `variable(unless(is_parameter))`: Can be used to apply attributes to all
  the variables that are not parameters.
- `field`: Can be used to apply attributes to non-static member variables
  in a record. This includes Objective-C ivars.
- `namespace`: Can be used to apply attributes to `namespace` declarations.
- `objc_interface`: Can be used to apply attributes to `@interface`
  declarations.
- `objc_protocol`: Can be used to apply attributes to `@protocol`
  declarations.
- `objc_category`: Can be used to apply attributes to category declarations,
  including class extensions.
- `objc_method`: Can be used to apply attributes to Objective-C methods,
  including instance and class methods. Implicit methods like implicit property
  getters and setters do not receive the attribute.
- `objc_method(is_instance)`: Can be used to apply attributes to Objective-C
  instance methods.
- `objc_property`: Can be used to apply attributes to `@property`
  declarations.
- `block`: Can be used to apply attributes to block declarations. This does
  not include variables/fields of block pointer type.

The use of `unless` in match rules is currently restricted to a strict set of
sub-rules that are used by the supported attributes. That means that even though
`variable(unless(is_parameter))` is a valid match rule,
`variable(unless(is_thread_local))` is not.

### Supported Attributes

Not all attributes can be used with the `#pragma clang attribute` directive.
Notably, statement attributes like `[[fallthrough]]` or type attributes
like `address_space` aren't supported by this directive. You can determine
whether or not an attribute is supported by the pragma by referring to the
`individual documentation for that attribute`.

The attributes are applied to all matching declarations individually, even when
the attribute is semantically incorrect. The attributes that aren't applied to
any declaration are not verified semantically.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

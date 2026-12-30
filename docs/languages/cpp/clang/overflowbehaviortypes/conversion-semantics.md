# OverflowBehaviorTypes: Conversion Semantics

Overflow behavior types are implicitly convertible to and from built-in
integral types with specific semantics for warnings and constant evaluation.

**Incompatible Overflow Behaviors:**

Attempting to assign or convert between types with incompatible overflow
behaviors (`trap` vs `wrap`) results in a compilation error, as these
represent fundamentally different behavioral contracts.

```c++
int __ob_trap a;
int __ob_wrap b;
a = b; // error: assigning to '__ob_trap int' from '__ob_wrap int' with
       // incompatible overflow behavior types ('__ob_trap' and '__ob_wrap')
```

The Diagnostics section further below details the exact diagnostics Clang
provides for overflow behavior types.

### Truncation Semantics

Truncation and overflow are related and are both often desirable in some
contexts and undesirable in others. To provide control over these behaviors,
overflow behavior types may also be used to control truncation instrumentation
at the type level.

Note that implicit integer truncation is not an undefined behavior in C. Due to
this, overflow behavior types make no special guarantees about whether implicit
integer truncation is defined or not -- the behavior is simply always defined.
Use of overflow behavior types in these contexts only control instrumentation
related to truncation.

When an overflow behavior type is involved as the source or destination type of
truncation, instrumentation checks behave as follows:

- **One or more types is 'trap'**: Truncation checks are inserted and may issue
  either a trap or sanitizer warning based on compiler settings.
- **One or more types is 'wrap'**: No truncation checks are added regardless of
  compiler flags because truncation with wrapping behavior well-defined. If any
  of the types is `trap` then the truncation rules match the behavior
  mentioned above.
- **Both types are standard integer types**: Behaviors surrounding standard
  integer types is unchanged.

```c++
void foo(char a, int __ob_trap b) {
  a = b; // truncation checks are inserted, may trap
}

void bar(char a, int __ob_wrap b) {
  a = b; // sanitizer truncation checks disallowed
}
```

Note that truncation itself is a form of overflow behavior - when a value is
too large to fit in the destination type, the high-order bits are discarded,
which is a wrapping behavior that `wrap` types are designed to handle
predictably.

### Constant Conversion Semantics

When converting constant values to overflow behavior types, the behavior
depends on the overflow behavior annotation and whether the conversion would
change the value:

**With 'wrap' types:**

Constant conversions that would overflow are accepted without warning when
assigning to or explicitly casting to `wrap` types, as wrapping is the
intended behavior:

```c++
short x1 = (int __ob_wrap)100000;        // OK: explicit wrap cast
short __ob_wrap x2 = (int)100000;        // OK: wrap destination
unsigned short __ob_wrap ux = 100000;    // OK: wrapping expected
```

**With 'trap' types:**

Constant conversions that would change the value generate a warning when the
destination is a `trap` type. This matches the behavior of regular non-OBT
constant conversions.

### Implicit Conversions Due to Assignment

Like with the basic integral types in C and C++, types on the right-hand side
of an assignment may be implicitly converted to match the left-hand side.

All built-in integral types can be implicitly converted to an overflow behavior
version.

```c++
char x = 1;
int __ob_wrap a = x; // x converted to __ob_wrap int
```

Assigning one overflow behavior type to another is legal only when the two
types have matching overflow behavior kinds (i.e., `wrap` and `wrap` or
`trap` and `trap`). Assigning overflow behavior types with differing
behavior kinds will result in an error.

```c++
int __ob_trap trap_var;
int __ob_wrap wrap_var;

trap_var = wrap_var; // error: assigning to '__ob_trap int' from
                     // '__ob_wrap int' with incompatible overflow
                     // behavior types ('__ob_trap' and '__ob_wrap')
```

However, conversions between compatible overflow behavior types (same kind,
different underlying widths or signedness) are allowed:

```c++
long __ob_wrap x = __LONG_MAX__;
int __ob_wrap a = x; // OK: both have 'wrap' behavior
```

### C++ Overload Resolution

For the purposes of C++ overload set formation, promotions or conversions to
and from overflow behavior types are of the same rank as normal integer
promotions and conversions. These rules have implications during overload
candidate selection which may lead to unexpected but correct ambiguity errors.

The example below shows potential ambiguity as matching just the underlying
type of an OBT parameter is not enough to precisely pick an overload candidate.

```c++
void foo(int __ob_trap a);
void foo(short a);

void bar(int a) {
  foo(a); // call to 'foo' is ambiguous
}
```

Most integral types can be implicitly converted to match OBT parameter types
and this can be done unambiguously in certain cases. Especially, when all other
candidates are not implicitly convertible.

```c++
void foo(int __ob_trap a);
void foo(char *a);

void bar(int a) {
  foo(a); // picks foo(__ob_trap int)
}
```

Overflow behavior types with differing kinds may also create ambiguity in
certain contexts.

```c++
void foo(int __ob_trap a);
void foo(int __ob_wrap a);

void bar(int a) {
  foo(a); // call to 'foo' is ambiguous
}
```

Overflow behavior types may also be used as template parameters and used within
C `_Generic` expressions.

### C \_Generic Expressions

Overflow behavior types may be used within C `_Generic` expressions.

Overflow behavior types do not match against their underlying types within C
`_Generic` expressions. This means that an OBT will not be considered
equivalent to its base type for generic selection purposes. OBTs will match
against exact types considering bitwidth, signedness and overflow
behavior kind.

```c++
int foo(int __ob_wrap x) {
  return _Generic(x, int: 1, char: 2, default: 3); // returns 3
}

int bar(int __ob_wrap x) {
  return _Generic(x, int __ob_wrap: 1, int: 2, default: 3); // returns 1
}
```

### C++ Template Specializations

Like with `_Generic`, each OBT is treated as a distinct type for template
specialization purposes, enabling precise type-based template selection.

```c++
template<typename T>
struct TypeProcessor {
  static constexpr int value = 0; // default case
};

template<>
struct TypeProcessor<int> {
  static constexpr int value = 1; // int specialization
};

template<>
struct TypeProcessor<int __ob_wrap> {
  static constexpr int value = 2; // __ob_wrap int specialization
};

template<>
struct TypeProcessor<int __ob_trap> {
  static constexpr int value = 3; // __ob_trap int specialization
};
```

When no exact template specialization exists for an OBT, it falls back to the
default template rather than matching the underlying type specialization,
maintaining type safety and avoiding unexpected behavior.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.

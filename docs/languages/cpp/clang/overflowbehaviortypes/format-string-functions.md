# OverflowBehaviorTypes: Format String Functions

When overflow behavior types are used with format string functions (printf-family
functions like `printf`, `fprintf`, `sprintf`, etc., and scanf-family
functions like `scanf`, `fscanf`, `sscanf`, etc.), they are treated based
on their underlying integer types for format specifier compatibility checking.
More generally, overflow behavior types are ABI-compatible with their underlying
types when passed to any varargs function.

```c++
#include <cstdio>

typedef int __ob_wrap wrap_int;
typedef unsigned int __ob_trap nowrap_uint;

void example() {
  wrap_int wi = 42;
  nowrap_uint su = 100;

  scanf("%d\n", &wi);   // OK: &wi treated as int* for %d
  printf("%d\n", wi);  // OK: wi treated as int for %d
  printf("%u\n", su);  // OK: su treated as unsigned int for %u
  printf("%s\n", wi);  // Error: int incompatible with %s (same as regular int)
}
```

This behavior ensures that overflow behavior types work seamlessly with existing
format string functions without requiring special format specifiers, while
still maintaining their overflow behavior semantics in arithmetic operations.

The format string checker uses the underlying type to determine compatibility,
so `int __ob_wrap` is fully compatible with `%d`, `%i`, `%x`, etc.,
just like a regular `int` would be.

### Incompatibility With Non-Integer Types

An error is issued when attempting to create an overflow behavior type from
a non-integer type.

```c++
typedef float __attribute__((overflow_behavior(wrap))) wrapping_float;
// error: 'overflow_behavior' attribute cannot be applied to non-integer type 'float'

typedef struct S { int i; } __attribute__((overflow_behavior(wrap))) S_t;
// error: 'overflow_behavior' attribute cannot be applied to non-integer type 'struct S'
```

### Incompatibility With `_Atomic`

Overflow behavior types do not compose with `_Atomic`. An error is issued for
any spelling of the combination.

```c++
typedef int __ob_trap trapping_int;

_Atomic trapping_int a;
// error: _Atomic cannot be applied to overflow behavior type '__ob_trap int'

_Atomic __ob_trap int b;
// error: __ob_trap specifier cannot be applied to atomic type '_Atomic(int)'
```

The reason is that atomic read-modify-write operations cannot carry the
guarantee. A compound assignment or increment on an `_Atomic` object lowers to
a single `atomicrmw` instruction, which is never instrumented — this is true of
plain atomic types under `-fsanitize=signed-integer-overflow` as well. A
`trap` type is defined as being checked regardless of the global flags in
effect, so permitting `_Atomic __ob_trap int` would mean silently honoring that
contract for some expressions and not others:

```c++
_Atomic trapping_int counter;
int x = counter + 1;  // checked
counter++;            // would NOT be checked: lowers to a bare atomicrmw
```

Rather than provide a guarantee that holds only for some uses of a type, the
combination is rejected outright. `wrap` is rejected as well, so that the rule
is a single one that does not depend on the behavior kind.

Instrumenting checked atomic read-modify-write operations would require
lowering them to a compare-exchange loop, which changes both the performance
characteristics and the memory-ordering story of the operation. That may be
revisited if a concrete use case appears; relaxing this error later is a
backwards-compatible change.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.

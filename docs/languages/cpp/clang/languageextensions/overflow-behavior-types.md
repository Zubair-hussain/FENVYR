# Clang Language Extensions: Overflow behavior types

Clang provides an extension that allows developers to annotate integer types
with explicit overflow behavior. This enables fine-grained control over whether
arithmetic operations should wrap on overflow (with two's complement semantics)
or be checked for overflow (trapping or reporting via sanitizers).

This feature is experimental and must be enabled with the `-cc1` option
`-fexperimental-overflow-behavior-types`.

Query for this feature with `__has_extension(overflow_behavior_types)`.

### Syntax

Overflow behavior can be specified using either attribute syntax or keyword
syntax:

**Attribute syntax:**

```c
typedef int __attribute__((overflow_behavior(wrap))) wrapping_int;
typedef int __attribute__((overflow_behavior(trap))) checked_int;
```

**Keyword syntax:**

```c
typedef int __ob_wrap wrapping_int;
typedef int __ob_trap checked_int;
```

The annotation can also be applied directly to variable declarations:

```c
int __ob_wrap counter = 0;
unsigned __ob_trap safe_index = 0;
```

### Semantics

**wrap behavior:**

When an integer type is annotated with `wrap` (or `__ob_wrap`), arithmetic
operations on values of that type use two's complement wrapping semantics on
overflow. This behavior is well-defined regardless of signedness. Compilers
must not optimize based on the assumption that overflow does not occur.

**trap behavior:**

When an integer type is annotated with `trap` (or `__ob_trap`), arithmetic
operations on values of that type are checked for overflow. If overflow occurs,
the program traps or reports via sanitizers (depending on compiler settings).

### Integer Promotions and Conversions

Overflow behavior types follow standard C integer promotion and conversion
rules. The overflow behavior annotation is preserved through implicit
promotions and conversions.

**Standard promotion rules apply:**

Integer literals without a suffix have type `int` (or a larger type if the
value requires it), following normal C rules. When such a literal is used in
an operation with an overflow behavior type, standard promotion rules determine
the result type, and the overflow behavior is propagated:

```c
typedef int __ob_wrap wrap_int;
wrap_int x = 100;
wrap_int y = x + 1;  // 1 is promoted; result is __ob_wrap int
```

**Combining different overflow behaviors:**

When operands have different overflow behaviors, `trap` takes precedence
over `wrap`:

```c
typedef int __ob_wrap wrap_int;
typedef int __ob_trap trap_int;
wrap_int a = 1;
trap_int b = 2;
auto c = a + b;  // Result is __ob_trap int (trap dominates)
```

**Conversion to standard types:**

When an overflow behavior type is converted to a standard integer type (without
an overflow behavior annotation), the overflow behavior is discarded. Compilers
may warn about this:

```c
typedef int __ob_wrap wrap_int;
wrap_int w = 42;
int i = w;  // Warning: discards overflow behavior
```

### Interaction with Compiler Flags

Overflow behavior annotations take precedence over global compiler flags:

- A `wrap` type wraps on overflow even when `-ftrapv` is enabled.
- A `trap` type is checked for overflow even when `-fwrapv` is enabled.

This allows mixing different overflow behaviors within the same program,
enabling developers to selectively apply wrapping or checking to specific
types while using different defaults elsewhere.

### Incompatible Assignments

Direct assignment between types with different overflow behaviors (`wrap`
vs `trap`) is an error:

```c
int __ob_wrap w;
int __ob_trap t;
w = t;  // Error: incompatible overflow behaviors
```

For more detailed documentation, see `OverflowBehaviorTypes`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

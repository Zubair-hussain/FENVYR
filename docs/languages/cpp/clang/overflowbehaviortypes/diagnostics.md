# OverflowBehaviorTypes: Diagnostics

Clang provides diagnostics to help developers manage overflow behavior types.

### Specification Errors and Warnings

When using overflow behavior types, several diagnostics help catch mistakes in
how the types are specified.

**Conflicting Specifications:**

An error is issued when both the keyword syntax and attribute syntax are used
with incompatible overflow behaviors on the same type:

```c++
int __ob_wrap __attribute__((overflow_behavior(trap))) x;
// error: conflicting overflow behavior specification; specifier
// specifies 'wrap' but attribute specifies 'trap'
```

**Redundant Specifications:**

A warning is issued when both syntax forms specify the same behavior, which is
redundant but allowed:

```c++
int __ob_wrap __attribute__((overflow_behavior(wrap))) x;
// warning: redundant overflow behavior specification; both specifier
// and attribute specify 'wrap'
```

**Feature Not Enabled:**

When overflow behavior types are used without enabling the feature via
`-fexperimental-overflow-behavior-types`, a warning is issued and the attribute is ignored:

```c++
// Without -fexperimental-overflow-behavior-types
int __attribute__((overflow_behavior(wrap))) x;
// warning: 'overflow_behavior' attribute is ignored because it is
// not enabled; pass -fexperimental-overflow-behavior-types
```

### -Woverflow-behavior-conversion

This warning group is issued when an overflow behavior type is implicitly
converted to a standard integer type, which may lead to the loss of the
specified overflow behavior.

```c++
typedef int __ob_wrap wrapping_int;

void some_function(int);

void another_function(wrapping_int w) {
  some_function(w); // warning: implicit conversion from 'wrapping_int' to
                    // 'int' discards overflow behavior
}
```

To fix this, you can explicitly cast the overflow behavior type to a standard
integer type.

```c++
typedef int __ob_wrap wrapping_int;

void some_function(int);

void another_function(wrapping_int w) {
  some_function(static_cast<int>(w)); // OK
}
```

This warning group includes
`-Wimplicit-overflow-behavior-conversion`, which includes
`-Wimplicit-overflow-behavior-conversion-assignment`,
`-Wimplicit-overflow-behavior-conversion-function-boundary`,
`-Wimplicit-overflow-behavior-conversion-function-boundary-pedantic`, and
`-Wimplicit-overflow-behavior-conversion-pedantic`.

**Note:** `-Woverflow-behavior-conversion` is implied by `-Wconversion`.

### -Wincompatible-pointer-types-discards-overflow-behavior

This warning (enabled by default) is issued when converting between pointer
types where overflow behavior information is discarded. This occurs when
assigning between pointers that differ only in their overflow behavior
annotation.

```c++
void example() {
  unsigned long __ob_trap *trap_ptr;
  unsigned long *regular_ptr;

  regular_ptr = trap_ptr; // warning: assigning to 'unsigned long *'
                          // from '__ob_trap unsigned long *' discards
                          // overflow behavior

  trap_ptr = regular_ptr; // warning: assigning to '__ob_trap unsigned long *'
                          // from 'unsigned long *' discards overflow behavior
}
```

This warning is part of the `-Wincompatible-pointer-types` group and helps
catch potential bugs where overflow behavior contracts may be inadvertently
lost through pointer conversions.

### -Wimplicit-overflow-behavior-conversion

This warning is issued when an overflow behavior type is implicitly converted
to a standard integer type as part of most conversions, which may lead to the
loss of the specified overflow behavior. This is the main warning in the
`-Woverflow-behavior-conversion` group.

```c++
typedef int __ob_wrap wrapping_int;

void some_function() {
  wrapping_int w = 1;
  int i = w; // warning: implicit conversion from 'wrapping_int' to 'int'
             // during assignment discards overflow behavior
             // [-Wimplicit-overflow-behavior-conversion]
}
```

Here's another example showing function parameter conversion with a `trap` type:

```c++
typedef int __ob_trap safe_int;

void bar(int x); // Function expects standard int

void foo() {
  safe_int s = 42;
  bar(s); // warning: implicit conversion from 'safe_int' to 'int'
                    // discards overflow behavior
                    // [-Wimplicit-overflow-behavior-conversion]
}
```

To fix this, you can explicitly cast the overflow behavior type to a standard
integer type.

```c++
typedef int __ob_wrap wrapping_int;
typedef int __ob_trap safe_int;

void some_function() {
  wrapping_int w = 1;
  int i = static_cast<int>(w); // OK
  int j = (int)w; // C-style OK
}

void bar(int x);

void foo() {
  safe_int s = 42;
  bar(static_cast<int>(s)); // OK
}
```

### -Wimplicit-overflow-behavior-conversion-assignment

This warning is issued specifically when an overflow behavior type is
implicitly converted to a standard integer type during assignment operations or
variable initialization. This is a subset of the more general
`-Wimplicit-overflow-behavior-conversion` warning, allowing developers to
control assignment-specific warnings separately. This warning is disabled by
default.

```c++
typedef int __ob_wrap wrapping_int;

void some_function() {
  wrapping_int w = 1;
  int i = w; // warning: implicit conversion from 'wrapping_int' to 'int'
             // during assignment discards overflow behavior
             // [-Wimplicit-overflow-behavior-conversion-assignment]
}
```

This also applies to variable initialization:

```c++
void another_example() {
  int __ob_trap safe = 42;
  int regular = safe; // warning: implicit conversion from '__ob_trap int'
                      // to 'int' during assignment discards overflow behavior
                      // [-Wimplicit-overflow-behavior-conversion-assignment]
}
```

This diagnostic can be controlled independently, allowing projects to suppress
assignment-related warnings while still receiving warnings for other types of
implicit conversions (such as function parameter passing).

Note that when assigning from a non-OBT type to an OBT type, no warning is
issued as overflow behavior is being added, not discarded:

```c++
void adding_obt_is_ok() {
  int plain = 42;
  int __ob_wrap wrapped = plain; // OK - adding overflow behavior, no warning
}
```

### -Wimplicit-overflow-behavior-conversion-assignment-pedantic

A less severe version of
`-Wimplicit-overflow-behavior-conversion-assignment` which is issued only
when an unsigned `wrap` type is implicitly converted to a standard unsigned
integer type during assignment. This is considered less problematic than other
conversions because unsigned integers already have well-defined wrapping
behavior by the C standard.

```c++
void example() {
  unsigned int __ob_wrap wrapped_uint = 42;
  unsigned int regular = wrapped_uint; // warning: implicit conversion from
                                       // '__ob_wrap unsigned int' to
                                       // 'unsigned int' during assignment
                                       // discards overflow behavior
                                       // [-Wimplicit-overflow-behavior-conversion-assignment-pedantic]
}
```

This warning is useful for projects that want to track all overflow behavior
annotations but consider unsigned wrapping conversions to be lower priority
than signed conversions or `trap` conversions.

### -Wimplicit-overflow-behavior-conversion-function-boundary

This warning (disabled by default) is issued when an overflow behavior type is
passed as an argument to a function parameter that does not have the same
overflow behavior annotation. This helps identify situations where overflow
behavior contracts may be lost at function boundaries.

```c++
void process_value(int x);  // Function expects standard int

void caller() {
  int __ob_trap safe_value = 42;
  process_value(safe_value); // warning: passing argument of type
                             // '__ob_trap int' to parameter of type 'int'
                             // discards overflow behavior at function boundary
                             // [-Wimplicit-overflow-behavior-conversion-function-boundary]
}
```

This warning can be particularly useful for catching cases where overflow
checking behavior is lost when crossing API boundaries. Both the general
version
(`-Wimplicit-overflow-behavior-conversion-function-boundary`) and a pedantic
version (`-Wimplicit-overflow-behavior-conversion-function-boundary-pedantic`)
for unsigned wrapping types are disabled by default.

To fix this warning, you can either:

1. Update the function parameter to accept the overflow behavior type:

```c++
void process_value(int __ob_trap x);  // Accept trap-annotated int

void caller() {
  int __ob_trap safe_value = 42;
  process_value(safe_value); // OK
}
```

2. Explicitly cast at the call site to acknowledge the loss of overflow behavior:

```c++
void process_value(int x);

void caller() {
  int __ob_trap safe_value = 42;
  process_value((int)safe_value); // OK - explicit cast
}
```

### -Wimplicit-overflow-behavior-conversion-function-boundary-pedantic

A less severe version of the warning above which is issued only in the case of
unsigned `wrap` types being passed to a function expecting a standard
unsigned integer type. This is a less problematic issue since the standard and
well-defined overflow procedure for unsigned integer types is essentially
`wrap`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.

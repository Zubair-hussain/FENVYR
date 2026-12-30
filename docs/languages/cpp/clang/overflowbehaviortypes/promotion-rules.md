# OverflowBehaviorTypes: Promotion Rules

Overflow behavior types (OBTs) follow the traditional C integer promotion and
conversion rules while propagating overflow behavior through implicit casts. This ensures compatibility with existing C semantics while
maintaining overflow behavior information throughout arithmetic expressions.

The resulting type characteristics for overflow behavior types (OBTs) across a
variety of scenarios is detailed below.

- **OBT and Standard Integer Type**: The result follows standard C conversion
  rules, with the overflow behavior applied to the standard result type.

  ```c++
  typedef char __ob_trap trap_char;
  trap_char c;
  unsigned long ul;
  auto result = c + ul; // result is __ob_trap unsigned long
  ```

- **Two OBTs with Same Behavior**: When both operands have the same overflow
  behavior, the result follows standard C arithmetic conversions with that
  behavior applied.

  ```c++
  typedef unsigned char __ob_wrap u8_wrap;
  typedef unsigned short __ob_wrap u16_wrap;
  u8_wrap a;
  u16_wrap b;
  auto result = a + b; // result is __ob_wrap int (C promotes both to int)
  ```

- **Two OBTs with Different Behaviors**: `trap` behavior dominates `wrap`
  behavior. The result follows standard C arithmetic conversions with `trap`
  behavior applied.

  ```c++
  typedef unsigned short __ob_wrap u16_wrap;
  typedef int __ob_trap int_trap;
  u16_wrap a;
  int_trap b;
  auto result = a + b; // result is __ob_trap int (C promotes u16->int, dominance gives trap)
  ```

| Operation Type                              | Result Type                                                     |
| ------------------------------------------- | --------------------------------------------------------------- |
| OBT + Standard Integer                      | Standard C conversion result with overflow behavior applied     |
| Same Kind OBTs (both `wrap` or both `trap`) | Standard C conversion result with common overflow behavior      |
| Different Kind OBTs (`wrap` + `trap`)       | Standard C conversion result with `trap` behavior (dominance)   |

**Overflow Behavior Dominance Rules:**

1. If either operand has `trap` behavior → result has `trap` behavior
2. If either operand has `wrap` behavior (and neither has ``` trap`) → result has ``wrap ``` behavior
3. Otherwise → no overflow behavior annotation

This model preserves traditional C semantics while ensuring overflow behavior
information is correctly propagated through arithmetic expressions.

### Pointer Semantics

Overflow behavior types can be used with pointers, where the overflow behavior
annotation applies to the pointee type. Pointers to overflow behavior types
have specific compatibility and conversion rules.

**Pointer Type Compatibility:**

Pointers to overflow behavior types are treated as distinct types from their
underlying types and from each other when they have different overflow
behaviors. This affects assignment, parameter passing, and other pointer
operations.

**Discarding Overflow Behavior:**

When assigning from a overflow behavior annotated type to a regular integer
type, the compiler issues a warning about discarding overflow behavior. This is
controlled by the `-Wincompatible-pointer-types-discards-overflow-behavior`
diagnostic.

```c++
unsigned long *px;
unsigned long __ob_trap *py;
unsigned long __ob_wrap *pz;

// Discarding overflow behavior - warns but allowed
px = py; // warning: assigning to 'unsigned long *' from
         // '__ob_trap unsigned long *' discards overflow behavior
py = px; // warning: assigning to '__ob_trap unsigned long *' from
         // 'unsigned long *' discards overflow behavior
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.

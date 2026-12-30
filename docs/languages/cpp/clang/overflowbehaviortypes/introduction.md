# OverflowBehaviorTypes: Introduction

Clang provides overflow behavior types that allow developers to have
fine-grained control over the overflow behavior of integer types. Overflow
behavior can be specified using either attribute syntax or keyword syntax to
control how arithmetic operations on a given integer type should behave upon
overflow. This is particularly useful for projects that need to balance
performance and safety, allowing developers to enable or disable overflow
checks for specific types.

Overflow behavior types can be enabled using the `-cc1` compiler option
`-fexperimental-overflow-behavior-types`.

**Note:** This feature is experimental. The flag spelling may change in future
releases as the feature matures.

There are two syntax options for specifying overflow behavior:

**Attribute syntax:**

```c++
__attribute__((overflow_behavior(behavior)))
```

Where `behavior` can be one of the following:

- `wrap`: Specifies that arithmetic operations on the integer type should
  wrap on overflow. This is equivalent to the behavior of `-fwrapv`, but it
  applies only to the attributed type and may be used with both signed and
  unsigned types. When this is enabled, UBSan's integer overflow and integer
  truncation checks (`signed-integer-overflow`,
  `unsigned-integer-overflow`, `implicit-signed-integer-truncation`, and
  `implicit-unsigned-integer-truncation`) are suppressed for the attributed
  type. Similar to `-fwrapv`, this behavior defines wrapping behavior which
  also disables eager compiler optimizations concerning undefined behaviors.
- `trap`: Specifies that arithmetic operations on the integer type should
  be checked for overflow. When using the `signed-integer-overflow` sanitizer
  or when using `-ftrapv` alongside a signed type, this is the default
  behavior. Using this, one may enforce overflow checks for a type even when
  `-fwrapv` is enabled globally.

**Keyword syntax:**

```c++
__ob_wrap       // equivalent to __attribute__((overflow_behavior(wrap)))
__ob_trap       // equivalent to __attribute__((overflow_behavior(trap)))
```

Either of these spellings can be applied to `typedef` declarations and to
integer types directly.

Arithmetic operations containing one or more overflow behavior types follow
standard C integer promotion and conversion rules while preserving overflow
behavior information.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.

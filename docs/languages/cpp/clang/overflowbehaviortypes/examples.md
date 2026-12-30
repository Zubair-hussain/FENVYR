# OverflowBehaviorTypes: Examples

Here are examples using both syntax options:

**Using attribute syntax with a typedef:**

```c++
typedef unsigned int __attribute__((overflow_behavior(trap))) non_wrapping_uint;

non_wrapping_uint add_one(non_wrapping_uint a) {
  return a + 1; // Overflow is checked for this operation.
}
```

**Using keyword syntax with a typedef:**

```c++
typedef unsigned int __ob_trap non_wrapping_uint;

non_wrapping_uint add_one(non_wrapping_uint a) {
  return a + 1; // Overflow is checked for this operation.
}
```

**Using attribute syntax with a type directly:**

```c++
int mul_alot(int n) {
  int __attribute__((overflow_behavior(wrap))) a = n;
  return a * 1337; // Potential overflow is not checked and is well-defined
}
```

**Using keyword syntax with a type directly:**

```c++
int mul_alot(int n) {
  int __ob_wrap a = n;
  return a * 1337; // Potential overflow is not checked and is well-defined
}
```

"Well-defined" overflow is consistent with two's complement wrap-around
semantics and won't be removed via eager compiler optimizations (like some
undefined behavior might).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.

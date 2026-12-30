# Allocation Tokens: Querying Token IDs with __builtin_infer_alloc_token

For use cases where the token ID must be known at compile time, Clang provides
a builtin function:

```c
size_t __builtin_infer_alloc_token(<args>, ...);
```

This builtin returns the token ID inferred from its argument expressions, which
mirror arguments normally passed to any allocation function. The argument
expressions are **unevaluated**, so it can be used with expressions that would
have side effects without any runtime impact. In the `typefunchashpointersplit`,
`typefunchash`, `random`, and `increment` modes, the builtin cannot be used in
constant expressions.

For example, it can be used as follows:

```c
struct MyType { ... };
void *__partition_alloc(size_t size, size_t partition);
#define partition_alloc(...) __partition_alloc(__VA_ARGS__, __builtin_infer_alloc_token(__VA_ARGS__))

void foo(void) {
    MyType *x = partition_alloc(sizeof(*x));
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AllocToken.html. Licence: Apache-2.0 with LLVM exceptions.

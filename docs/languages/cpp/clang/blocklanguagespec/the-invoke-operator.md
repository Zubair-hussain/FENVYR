# Language Specification for Blocks: The Invoke Operator

Blocks are `invoked` using function call syntax with a
list of expression parameters of types corresponding to the
declaration and returning a result type also according to the
declaration. Given:

```c
int (^x)(char);
void (^z)(void);
int (^(*y))(char) = &x;
```

the following are all legal Block invocations:

```c
x('a');
(*y)('a');
(true ? x : *y)('a')
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/BlockLanguageSpec.html. Licence: Apache-2.0 with LLVM exceptions.

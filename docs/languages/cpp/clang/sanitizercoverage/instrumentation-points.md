# SanitizerCoverage: Instrumentation points

Sanitizer Coverage offers different levels of instrumentation.

- `edge` (default): edges are instrumented (see below).
- `bb`: basic blocks are instrumented.
- `func`: only the entry block of every function will be instrumented.

Use these flags together with `trace-pc-guard` or `trace-pc`,
like this: `-fsanitize-coverage=func,trace-pc-guard`.

When `edge` or `bb` is used, some of the edges/blocks may still be left
uninstrumented (pruned) if such instrumentation is considered redundant.
Use `no-prune` (e.g. `-fsanitize-coverage=bb,no-prune,trace-pc-guard`)
to disable pruning. This could be useful for better coverage visualization.

### Edge coverage

Consider this code:

```c++
void foo(int *a) {
  if (a)
    *a = 0;
}
```

It contains 3 basic blocks, let's name them A, B, C:

```none
A
|\
| \
|  B
| /
|/
C
```

If blocks A, B, and C are all covered we know for certain that the edges A=>B
and B=>C were executed, but we still don't know if the edge A=>C was executed.
Such edges of control flow graph are called
[critical](https://en.wikipedia.org/wiki/Control_flow_graph#Special_edges).
The edge-level coverage simply splits all critical edges by introducing new
dummy blocks and then instruments those blocks:

```none
A
|\
| \
D  B
| /
|/
C
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.

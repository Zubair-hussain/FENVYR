# SanitizerCoverage: Tracing control flow

With `-fsanitize-coverage=control-flow` the compiler will create a table to collect
control flow for each function. More specifically, for each basic block in the function,
two lists are populated. One list for successors of the basic block and another list for
non-intrinsic called functions.

**TODO:** in the current implementation, indirect calls are not tracked
and are only marked with special value (-1) in the list.

Each table row consists of the basic block address
followed by `null`-ended lists of successors and callees.
The table is encoded in a special section named `sancov_cfs`

Example:

```c++
int foo (int x) {
  if (x > 0)
    bar(x);
  else
    x = 0;
  return x;
}
```

The code above contains 4 basic blocks, let's name them A, B, C, D:

```none
A
|\
| \
B  C
| /
|/
D
```

The collected control flow table is as follows:
`A, B, C, null, null, B, D, null, @bar, null, C, D, null, null, D, null, null.`

Users need to implement a single function to capture the CF table at startup:

```c++
extern "C"
void __sanitizer_cov_cfs_init(const uintptr_t *cfs_beg,
                              const uintptr_t *cfs_end) {
  // [cfs_beg,cfs_end) is the array of ptr-sized integers representing
  // the collected control flow.
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.

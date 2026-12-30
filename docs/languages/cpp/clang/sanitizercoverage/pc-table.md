# SanitizerCoverage: PC-Table

**Experimental, may change or disappear in future**

**Note:** this instrumentation might be incompatible with dead code stripping
(`-Wl,-gc-sections`) for linkers other than LLD, thus resulting in a
significant binary size overhead. For more information, see
[Bug 34636](https://bugs.llvm.org/show_bug.cgi?id=34636).

With `-fsanitize-coverage=pc-table` the compiler will create a table of
instrumented PCs. Requires either `-fsanitize-coverage=inline-8bit-counters`,
or `-fsanitize-coverage=inline-bool-flag`, or `-fsanitize-coverage=trace-pc-guard`.

Users need to implement a single function to capture the PC table at startup:

```c++
extern "C"
void __sanitizer_cov_pcs_init(const uintptr_t *pcs_beg,
                              const uintptr_t *pcs_end) {
  // [pcs_beg,pcs_end) is the array of ptr-sized integers representing
  // pairs [PC,PCFlags] for every instrumented block in the current DSO.
  // Capture this array in order to read the PCs and their Flags.
  // The number of PCs and PCFlags for a given DSO is the same as the number
  // of 8-bit counters (-fsanitize-coverage=inline-8bit-counters), or
  // boolean flags (-fsanitize-coverage=inline=bool-flags), or trace_pc_guard
  // callbacks (-fsanitize-coverage=trace-pc-guard).
  // A PCFlags describes the basic block:
  //  * bit0: 1 if the block is the function entry block, 0 otherwise.
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.

# SanitizerCoverage: Tracing PCs

With `-fsanitize-coverage=trace-pc` the compiler will insert
`__sanitizer_cov_trace_pc()` on every edge.
With an additional `...=trace-pc,indirect-calls` flag
`__sanitizer_cov_trace_pc_indirect(void *callee)` will be inserted on every indirect call.

With `-fsanitize-coverage=trace-pc-entry-exit` the compiler will insert
`__sanitizer_cov_trace_pc_entry()` on function entry, and insert
`__sanitizer_cov_trace_pc_exit()` on function return;
`-fsanitize-coverage=trace-pc` or `-fsanitize-coverage=trace-pc-guard` must
still be passed to instrument all basic blocks.

With the combination `-fsanitize-coverage=trace-pc-entry-exit,trace-pc`,
`__sanitizer_cov_trace_pc()` will be omitted in the entry basic block because
the block is already covered by `__sanitizer_cov_trace_pc_entry()`, which can
be used to both record that the function has been entered and record coverage of
the entry basic block.
However, with `-fsanitize-coverage=trace-pc-entry-exit,trace-pc-guard`, both
callbacks are called for the entry block because
`__sanitizer_cov_trace_pc_entry()` does not provide a `guard_variable`.

These callbacks are not implemented in the Sanitizer run-time and should be defined
by the user.
This mechanism is used for fuzzing the Linux kernel
(<https://github.com/google/syzkaller>).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.

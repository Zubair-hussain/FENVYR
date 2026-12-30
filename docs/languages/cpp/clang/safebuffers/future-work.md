# C++ Safe Buffers: Future Work

The `-Wunsafe-buffer-usage` technology is in active development. The warning
is largely ready for everyday use but it is continuously improved to reduce
unnecessary noise as well as cover some of the trickier unsafe operations.

### Fix-It Hints for `-Wunsafe-buffer-usage`

A code transformation tool is in development that can semi-automatically
transform large bodies of code to follow the C++ Safe Buffers programming model.
It can currently be accessed by passing the experimental flag
`-fsafe-buffer-usage-suggestions` in addition to `-Wunsafe-buffer-usage`.

Fixits produced this way currently assume the default approach described
in this document as they suggest standard containers and views (most notably
`std::span` and `std::array`) as replacements for raw buffer pointers.
This also additionally requires libc++ hardening in order to make the runtime
bounds checks actually happen.

### Static Analysis to Identify Suspicious Sources of Bounds Information

The unsafe constructor `span(pointer, size)` is often a necessary evil
when it comes to interoperation with unsafe code. However, passing the
correct bounds information to such constructor is often difficult.
In order to detect those `span(target_pointer, source_size)` anti-patterns,
path-sensitive analysis performed by [the clang static analyzer](https://clang-analyzer.llvm.org) can be taught to identify situations
when the pointer and the size are coming from "suspiciously different" sources.

Such analysis will be able to identify the source of information with
significantly higher precision than that of the compiler, making it much better
at identifying incorrect bounds information in your code while producing
significantly fewer warnings. It will also need to bypass
`#pragma clang unsafe_buffer_usage` suppressions and "see through"
unsafe wrappers such as `unsafe_forge_span` -- something that
the static analyzer is naturally capable of doing.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SafeBuffers.html. Licence: Apache-2.0 with LLVM exceptions.

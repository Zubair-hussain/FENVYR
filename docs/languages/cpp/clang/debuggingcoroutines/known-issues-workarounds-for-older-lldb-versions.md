# Debugging C++ Coroutines: Known issues & workarounds for older LLDB versions

LLDB before 21.0 did not yet show the `__coro_frame` inside
`coroutine_handle`. To inspect the coroutine frame, you had to use the
approach described in the `devirtualization` section.

LLDB before 18.0 hid the `__promise` and `__coro_frame`
variables by default. The variables are still present, but they need to be
explicitly added to the "watch" pane in VS Code or requested via
`print __promise` and `print __coro_frame` from the debugger console.

LLDB before 16.0 did not yet provide a pretty-printer for
`std::coroutine_handle`. To inspect the coroutine handle, you had to manually
use the approach described in the `devirtualization`
section.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/DebuggingCoroutines.html. Licence: Apache-2.0 with LLVM exceptions.

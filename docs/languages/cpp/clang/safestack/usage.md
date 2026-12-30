# SafeStack: Usage

To enable SafeStack, just pass `-fsanitize=safe-stack` flag to both compile
and link command lines.

### Supported Platforms

SafeStack was tested on Linux, NetBSD, FreeBSD and macOS.

### Low-level API

#### `__has_feature(safe_stack)`

In some rare cases one may need to execute different code depending on
whether SafeStack is enabled. The macro `__has_feature(safe_stack)` can
be used for this purpose.

```c
#if __has_feature(safe_stack)
// code that builds only under SafeStack
#endif
```

#### `__attribute__((no_sanitize("safe-stack")))`

Use `__attribute__((no_sanitize("safe-stack")))` on a function declaration
to specify that the safe stack instrumentation should not be applied to that
function, even if enabled globally (see `-fsanitize=safe-stack` flag). This
attribute may be required for functions that make assumptions about the
exact layout of their stack frames.

All local variables in functions with this attribute will be stored on the safe
stack. The safe stack remains unprotected against memory errors when accessing
these variables, so extra care must be taken to manually ensure that all such
accesses are safe. Furthermore, the addresses of such local variables should
never be stored on the heap, as it would leak the location of the SafeStack.

#### `sanitizer/safestack_interface.h`

To use the low-level API, include the header `<sanitizer/safestack_interface.h>`.

#### `__safestack_get_unsafe_stack_ptr()`

This function returns current unsafe stack pointer of the current thread.

#### `__safestack_get_unsafe_stack_bottom()`

This function returns a pointer to the bottom of the unsafe stack of the
current thread.

#### `__safestack_get_unsafe_stack_top()`

This function returns a pointer to the top of the unsafe stack of the
current thread.

#### Deprecated Builtins

The following builtins are still supported but are deprecated and will emit a
warning. Use the corresponding functions from `<sanitizer/safestack_interface.h>`
instead.

#### `__builtin___get_unsafe_stack_ptr()`

Deprecated alias for `__safestack_get_unsafe_stack_ptr()`.

#### `__builtin___get_unsafe_stack_bottom()`

Deprecated alias for `__safestack_get_unsafe_stack_bottom()`.

#### `__builtin___get_unsafe_stack_top()`

Deprecated alias for `__safestack_get_unsafe_stack_top()`.

#### `__builtin___get_unsafe_stack_start()`

Deprecated alias for `__safestack_get_unsafe_stack_bottom()`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SafeStack.html. Licence: Apache-2.0 with LLVM exceptions.

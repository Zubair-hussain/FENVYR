# AddressSanitizer: Issue Suppression

AddressSanitizer is not expected to produce false positives. If you see one,
look again; most likely it is a true positive!

### Suppressing Reports in External Libraries

Runtime interposition allows AddressSanitizer to find bugs in code that is
not being recompiled. If you run into an issue in external libraries, we
recommend immediately reporting it to the library maintainer so that it
gets addressed. However, you can use the following suppression mechanism
to unblock yourself and continue on with the testing. This suppression
mechanism should only be used for suppressing issues in external code; it
does not work on code recompiled with AddressSanitizer. To suppress errors
in external libraries, set the `ASAN_OPTIONS` environment variable to point
to a suppression file. You can either specify the full path to the file or the
path of the file relative to the location of your executable.

```bash
ASAN_OPTIONS=suppressions=MyASan.supp
```

Each non-empty line of the suppression file represents one suppression of the
form `suppression_type:suppression_pattern`. Supported types are:

- `interceptor_via_fun`: Suppress errors when the given function is in the caller stack trace.
- `interceptor_via_lib`: Suppress errors when the call originates from the given library.
- `interceptor_name`: Suppress an interceptor by function name directly (e.g., `interceptor_name:memcpy`).
- `odr_violation`: Suppress One Definition Rule violation reports for global variables.
- `alloc_dealloc_mismatch`: Suppress allocation/deallocation mismatch errors for specific functions in the stack trace.

```bash
interceptor_via_fun:NameOfCFunctionToSuppress
interceptor_via_fun:-[ClassName objCMethodToSuppress:]
interceptor_via_lib:NameOfTheLibraryToSuppress
interceptor_name:memcpy
odr_violation:my_global_var
alloc_dealloc_mismatch:my_allocator_fn
```

Alternatively, you can provide default suppressions at compile time by defining
the `__asan_default_suppressions` function in your source code:

```c++
#include <sanitizer/asan_interface.h>

extern "C" const char *__asan_default_suppressions() {
  return "interceptor_via_lib:NameOfTheLibraryToSuppress\n"
         "interceptor_name:memcpy\n";
}
```

### Conditional Compilation with `__has_feature(address_sanitizer)`

In some cases one may need to execute different code depending on whether
AddressSanitizer is enabled.
`__has_feature` can be used for
this purpose.

```c
#if defined(__has_feature)
#  if __has_feature(address_sanitizer)
// code that builds only under AddressSanitizer
#  endif
#endif
```

### Disabling Instrumentation with `__attribute__((no_sanitize("address")))`

Some code should not be instrumented by AddressSanitizer. One may use
the attribute `__attribute__((no_sanitize("address")))` (which has
deprecated synonyms `no_sanitize_address` and
`no_address_safety_analysis`) to disable instrumentation of a
particular function. This attribute may not be supported by other
compilers, so we suggest to use it together with
`__has_feature(address_sanitizer)`.

The same attribute used on a global variable prevents AddressSanitizer
from adding redzones around it and detecting out of bounds accesses.

AddressSanitizer also supports
`__attribute__((disable_sanitizer_instrumentation))`. This attribute
works similarly to `__attribute__((no_sanitize("address")))`, but it also
prevents instrumentation performed by other sanitizers.

### Interaction of Inlining with Disabling Sanitizer Instrumentation

- A `no_sanitize` function will not be inlined heuristically by the compiler into a sanitized function.
- An `always_inline` function will adopt the instrumentation status of the function it is inlined into.
- Forcibly combining `no_sanitize` and `__attribute__((always_inline))` is not supported, and will often lead to unexpected results. To avoid mixing these attributes, use:

```c
// Note, __has_feature test for sanitizers is deprecated, and Clang will support __SANITIZE_<sanitizer>__ similar to GCC.
#if __has_feature(address_sanitizer) || defined(__SANITIZE_ADDRESS__) || ... <other sanitizers>
#define ALWAYS_INLINE_IF_UNINSTRUMENTED
#else
#define ALWAYS_INLINE_IF_UNINSTRUMENTED __attribute__((always_inline))
#endif
```

### Explicit Sanitizer Checks with `__builtin_allow_sanitize_check`

The `__builtin_allow_sanitize_check("address")` builtin can be used to
conditionally execute code depending on whether AddressSanitizer checks are
enabled and permitted by the current policy (after inlining). This is
particularly useful for inserting explicit, sanitizer-specific checks around
operations like syscalls or inline assembly, which might otherwise be unchecked
by the sanitizer.

Example:

```c
void __asan_load8(void *);

inline __attribute__((always_inline))
void my_helper(void *addr) {
  if (__builtin_allow_sanitize_check("address"))
    __asan_load8(addr);
  // ... actual logic, e.g. inline assembly ...
  asm volatile ("..." : : "r" (addr) : "memory");
}

void instrumented_function() {
  ...
  my_helper(buf); // checks are active
  ...
}

__attribute__((no_sanitize("address")))
void uninstrumented_function() {
  ...
  my_helper(buf); // checks are skipped
  ...
}
```

### Disabling container overflow checks

#### Runtime suppression

Container overflow checks can be disabled at runtime using the
`ASAN_OPTIONS=detect_container_overflow=0` environment variable.

#### Compile time suppression

`-D__SANITIZER_DISABLE_CONTAINER_OVERFLOW__` can be used at compile time to
disable container overflow checks if the container library has added support
for this define.

To support a standard way to disable container overflow checks at compile time,
library developers should use this definition in conjunction with the
AddressSanitizer feature test to conditionally include container overflow
related code compiled into user code:

The recommended form is

```c
// include the sanitizer common interfaces
#include <sanitizer/common_interface_defs.h>

#if __has_feature(address_sanitizer)
// Container overflow detection enabled - include annotations
__sanitizer_annotate_contiguous_container(beg, end, old_mid, new_mid);
#endif
```

This pattern ensures that:

- Container overflow annotations are only included when AddressSanitizer is
  enabled
- Container overflow detection can be disabled by passing
  `-D__SANITIZER_DISABLE_CONTAINER_OVERFLOW__` to the compiler

### Suppressing Errors in Recompiled Code (Ignorelist)

AddressSanitizer supports `src` and `fun` entity types in
`SanitizerSpecialCaseList`, that can be used to suppress error reports
in the specified source files or functions. Additionally, AddressSanitizer
introduces `global` and `type` entity types that can be used to
suppress error reports for out-of-bound access to globals with certain
names and types (you may only specify class or struct types).

You may use an `init` category to suppress reports about initialization-order
problems happening in certain source files or with certain global variables.

```bash
# Suppress error reports for code in a file or in a function:
src:bad_file.cpp
# Ignore all functions with names containing MyFooBar:
fun:*MyFooBar*
# Disable out-of-bound checks for global:
global:bad_array
# Disable out-of-bound checks for global instances of a given class ...
type:Namespace::BadClassName
# ... or a given struct. Use wildcard to deal with anonymous namespace.
type:Namespace2::*::BadStructName
# Disable initialization-order checks for globals:
global:bad_init_global=init
type:*BadInitClassSubstring*=init
src:bad/init/files/*=init
```

### Suppressing memory leaks

Memory leak reports produced by `LeakSanitizer` (when run as part of
AddressSanitizer) can be suppressed at runtime via `LSAN_OPTIONS=suppressions=...`
or at compile time via `__lsan_default_suppressions()`. See `LeakSanitizer`
for full details on suppression rules, default options, and programmatic APIs.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AddressSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

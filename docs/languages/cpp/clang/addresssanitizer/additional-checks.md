# AddressSanitizer: Additional Checks

### Initialization order checking

AddressSanitizer can optionally detect dynamic initialization order problems,
when initialization of globals defined in one translation unit uses
globals defined in another translation unit. To enable this check at runtime,
you should set environment variable
`ASAN_OPTIONS=check_initialization_order=1`.

Note that this option is not supported on macOS.

### Stack Use After Return (UAR)

AddressSanitizer can optionally detect stack use after return problems.
This is available by default, or explicitly
(`-fsanitize-address-use-after-return=runtime`).
To disable this check at runtime, set the environment variable
`ASAN_OPTIONS=detect_stack_use_after_return=0`.

Enabling this check (`-fsanitize-address-use-after-return=always`) will
reduce code size. The code size may be reduced further by completely
eliminating this check (`-fsanitize-address-use-after-return=never`).

To summarize: `-fsanitize-address-use-after-return=<mode>`
:   - `never`: Completely disables detection of UAR errors (reduces code size).
    - `runtime`: Adds the code for detection, but it can be disabled via the
      runtime environment (`ASAN_OPTIONS=detect_stack_use_after_return=0`).
    - `always`: Enables detection of UAR errors in all cases. (reduces code
      size, but not as much as `never`).

### Container Overflow Detection

AddressSanitizer can detect overflows in containers with custom allocators
(such as std::vector) where the library developers have added calls into the
AddressSanitizer runtime to indicate which memory is poisoned etc.

Note that this feature is prone to false positives:
:   - Partially poisoning objects on stack, e.g. for small string optimization, can
      cause both false positives and negatives.
    - If the binary is partially AddressSanitizer instrumented, these
      checks can cause false positives.

See [Disabling container overflow checks](#disabling-container-overflow-checks) for details on suppressing checks.

### Memory leak detection

For more information on leak detector in AddressSanitizer, see
`LeakSanitizer`. The leak detection is turned on by default on Linux,
and can be enabled using `ASAN_OPTIONS=detect_leaks=1` on macOS;
however, it is not yet supported on other platforms.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AddressSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

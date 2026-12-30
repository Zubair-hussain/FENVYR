# Hardware-assisted AddressSanitizer Design Documentation: Comparison with AddressSanitizer

HWASAN:
: - Is less portable than `AddressSanitizer`
    as it relies on hardware [Address Tagging][address tagging] (AArch64).
    Address Tagging can be emulated with compiler instrumentation,
    but it will require the instrumentation to remove the tags before
    any load or store, which is infeasible in any realistic environment
    that contains non-instrumented code.
  - May have compatibility problems if the target code uses higher
    pointer bits for other purposes.
  - May require changes in the OS kernels (e.g. Linux seems to dislike
    tagged pointers passed from address space:
    <https://www.kernel.org/doc/Documentation/arm64/tagged-pointers.txt>).
  - **Does not require redzones to detect buffer overflows**,
    but the buffer overflow detection is probabilistic, with roughly
    `1/(2**TS)` chance of missing a bug (6.25% or 0.39% with 4 and 8-bit TS
    respectively).
  - **Does not require quarantine to detect heap-use-after-free,
    or stack-use-after-return**.
    The detection is similarly probabilistic.

The memory overhead of HWASAN is expected to be much smaller
than that of AddressSanitizer:
`1/TG` extra memory for the shadow
and some overhead due to `TG`-aligning all objects.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.

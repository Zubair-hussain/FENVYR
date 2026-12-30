# ShadowCallStack: Example

The following example code:

```c++
int foo() {
  return bar() + 1;
}
```

Generates the following aarch64 assembly when compiled with `-O2`:

```none
stp     x29, x30, [sp, #-16]!
mov     x29, sp
bl      bar
add     w0, w0, #1
ldp     x29, x30, [sp], #16
ret
```

Adding `-fsanitize=shadow-call-stack` would output the following assembly:

```none
str     x30, [x18], #8
stp     x29, x30, [sp, #-16]!
mov     x29, sp
bl      bar
add     w0, w0, #1
ldp     x29, x30, [sp], #16
ldr     x30, [x18, #-8]!
ret
```

[android-avoids-this]: https://android.googlesource.com/platform/bionic/+/808d176e7e0dd727c7f929622ec017f6e065c582/libc/arch-arm64/bionic/setjmp.S#49
[android-changed]: https://android-review.googlesource.com/c/platform/frameworks/av/+/837745
[android-example]: https://android-review.googlesource.com/c/platform/frameworks/base/+/803717
[android-will-do-this]: https://android-review.googlesource.com/c/platform/bionic/+/891622
[anc]: https://www.vusec.net/projects/anc/
[cet]: https://software.intel.com/sites/default/files/managed/4d/2a/control-flow-enforcement-technology-preview.pdf
[clang-701-doc]: https://releases.llvm.org/7.0.1/tools/clang/docs/ShadowCallStack.html
[rfg]: https://xlab.tencent.com/en/2016/11/02/return-flow-guard/
[safestack-bypass]: https://www.blackhat.com/docs/eu-16/materials/eu-16-Goktas-Bypassing-Clangs-SafeStack.pdf
[scs-cartography]: https://eyalitkin.wordpress.com/2017/09/01/cartography-lighting-up-the-shadows/
[scs-runtime]: https://android.googlesource.com/platform/bionic/+/808d176e7e0dd727c7f929622ec017f6e065c582/libc/bionic/pthread_create.cpp#128
[zicfiss]: https://github.com/riscv/riscv-cfi/blob/main/cfi_backward.adoc

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ShadowCallStack.html. Licence: Apache-2.0 with LLVM exceptions.

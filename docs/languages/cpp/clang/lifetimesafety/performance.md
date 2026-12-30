# Lifetime Safety Analysis: Performance

Lifetime analysis relies on Clang's CFG (Control Flow Graph). For functions
with very large or complex CFGs, analysis time can sometimes be significant. To mitigate
this, the analysis allows to skip functions where the number of CFG blocks exceeds
a certain threshold, controlled by the `-lifetime-safety-max-cfg-blocks=N` language
option.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LifetimeSafety.html. Licence: Apache-2.0 with LLVM exceptions.

# Source-based Code Coverage: Compiling with coverage enabled

To compile code with coverage enabled, pass `-fprofile-instr-generate
-fcoverage-mapping` to the compiler:

```console
# Step 1: Compile with coverage enabled.
% clang++ -fprofile-instr-generate -fcoverage-mapping foo.cc -o foo
```

Note that linking together code with and without coverage instrumentation is
supported. Uninstrumented code simply won't be accounted for in reports.

To compile code with Modified Condition/Decision Coverage (MC/DC) enabled,
pass `-fcoverage-mcdc` in addition to the clang options specified above.
MC/DC is an advanced form of code coverage most applicable to the embedded
space.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SourceBasedCodeCoverage.html. Licence: Apache-2.0 with LLVM exceptions.

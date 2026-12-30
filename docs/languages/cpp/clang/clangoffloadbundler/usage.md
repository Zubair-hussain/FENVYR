# Clang Offload Bundler: Usage

This tool can be used as follows for bundling:

```
clang-offload-bundler -targets=triple1,triple2 -type=ii -inputs=a.triple1.ii,a.triple2.ii -outputs=a.ii
```

or, it can be used as follows for unbundling:

```
clang-offload-bundler -targets=triple1,triple2 -type=ii -outputs=a.triple1.ii,a.triple2.ii -inputs=a.ii -unbundle
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.

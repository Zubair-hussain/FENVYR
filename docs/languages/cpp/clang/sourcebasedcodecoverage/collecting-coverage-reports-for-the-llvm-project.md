# Source-based Code Coverage: Collecting coverage reports for the llvm project

To prepare a coverage report for llvm (and any of its sub-projects), add
`-DLLVM_BUILD_INSTRUMENTED_COVERAGE=On` to the CMake configuration. Raw
profiles will be written to `$BUILD_DIR/profiles/`. To prepare an html
report, run `llvm/utils/prepare-code-coverage-artifact.py`.

To specify an alternate directory for raw profiles, use
`-DLLVM_PROFILE_DATA_DIR`. To change the size of the profile merge pool, use
`-DLLVM_PROFILE_MERGE_POOL_SIZE`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SourceBasedCodeCoverage.html. Licence: Apache-2.0 with LLVM exceptions.

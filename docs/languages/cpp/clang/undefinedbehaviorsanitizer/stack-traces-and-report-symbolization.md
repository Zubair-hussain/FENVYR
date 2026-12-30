# UndefinedBehaviorSanitizer: Stack traces and report symbolization

If you want UBSan to print symbolized stack trace for each error report, you
will need to:

1. Compile with `-g`, `-fno-sanitize-merge` and `-fno-omit-frame-pointer`
   to get proper debug information in your binary.
2. Run your program with environment variable
   `UBSAN_OPTIONS=print_stacktrace=1`.
3. Make sure `llvm-symbolizer` binary is in `PATH`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

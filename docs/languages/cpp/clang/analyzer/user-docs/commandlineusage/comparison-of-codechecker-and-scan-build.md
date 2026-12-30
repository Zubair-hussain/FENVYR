# Command Line Usage: scan-build and CodeChecker: Comparison of CodeChecker and scan-build

The static analyzer is by design a GUI tool originally intended to be consumed by the XCode IDE.
Its purpose is to find buggy execution paths in the program, and such paths are very hard to comprehend by looking at a non-interactive standard output.
It is possible, however, to invoke the static analyzer from the command line in order to obtain analysis results, and then later view them interactively in a graphical interface.
The following tools are used commonly to run the analyzer from the command line.
Both tools are wrapper scripts to drive the analysis and the underlying invocations of the Clang compiler:

1. [scan-build](#scan-build) is an old and simple command line tool that emits static analyzer warnings as HTML files while compiling your project. You can view the analysis results in your web browser; the utility script `scan-view` can provide a trivial HTTP server that servers these result files.
   : - Is available as a part of the LLVM project (together with `scan-view`).
     - Useful for individual developers who simply want to view static analysis results at their desk, or in a very simple collaborative environment.
     - Works on all major platforms (Windows, Linux, macOS) and is available as a package in many Linux distributions.
     - Does not include support for cross-translation-unit analysis.
2. [CodeChecker](#codechecker) is a driver and web server that runs the static analyzer on your projects on demand and maintains a database of issues.
   : - Open source, but out-of-tree, i.e. not part of the LLVM project.
     - Perfect for managing large amounts of thee static analyzer warnings in a collaborative environment.
     - Generally much more feature-rich than scan-build.
     - Supports incremental analysis: Results can be stored in a database, subsequent analysis runs can be compared to list the newly added defects.
     - `CrossTranslationUnit` is supported fully on Linux via CodeChecker.
     - Can also run clang-tidy checks and various other analysis tools.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/CommandLineUsage.html. Licence: Apache-2.0 with LLVM exceptions.

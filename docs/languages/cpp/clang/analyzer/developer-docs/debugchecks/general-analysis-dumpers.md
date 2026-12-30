# Debug Checks: General Analysis Dumpers

These checkers are used to dump the results of various infrastructural analyses
to stderr. Some checkers also have "view" variants, which will display a graph
using a 'dot' format viewer (such as Graphviz on macOS) instead.

- debug.DumpCallGraph, debug.ViewCallGraph: Show the call graph generated for
  the current translation unit. This is used to determine the order in which to
  analyze functions when inlining is enabled.
- debug.DumpCFG, debug.ViewCFG: Show the CFG generated for each top-level
  function being analyzed.
- debug.DumpDominators: Shows the dominance tree for the CFG of each top-level
  function.
- debug.DumpLiveVars: Show the results of live variable analysis for each
  top-level function being analyzed.
- debug.DumpLiveExprs: Show the results of live expression analysis for each
  top-level function being analyzed.
- debug.ViewExplodedGraph: Show the Exploded Graphs generated for the
  analysis of different functions in the input translation unit. When there
  are several functions analyzed, display one graph per function. Beware
  that these graphs may grow very large, even for small functions.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/DebugChecks.html. Licence: Apache-2.0 with LLVM exceptions.

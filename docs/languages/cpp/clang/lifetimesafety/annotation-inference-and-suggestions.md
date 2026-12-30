# Lifetime Safety Analysis: Annotation Inference and Suggestions

In addition to detecting lifetime violations, the analysis can suggest adding
`[[clang::lifetimebound]]` to function parameters or methods when it detects
that a pointer/reference to a parameter or `this` escapes via the return
value. This helps improve API contracts and allows the analysis to perform
more accurate checks in calling code.

To enable annotation suggestions, use `-Wlifetime-safety-suggestions`.

Fix-it hints normally insert `[[clang::lifetimebound]]`. If a visible
object-like macro expands to `[[clang::lifetimebound]]` or
`__attribute__((lifetimebound))`, Clang will use the last such macro
visible at the insertion point. To force a project-specific macro spelling,
use `-lifetime-safety-lifetimebound-macro=<macro>`.

```c++
#include <string_view>

// The analysis will suggest adding [[clang::lifetimebound]] to 'a'.
std::string_view return_view(std::string_view a) {
                          // ^^^^^^^^^^^^^^^^^^
                          // warning: parameter 'a' should be marked [[clang::lifetimebound]]
  return a;               // note: param returned here
}
```

### Translation-Unit-Wide Analysis and Inference

By default, lifetime analysis is intra-procedural for error checking.
However, for annotation inference to be effective, lifetime information needs
to propagate across function calls. You can enable experimental
translation-unit-wide analysis using:

- `-flifetime-safety-inference`: Enables inference of `lifetimebound`
  attributes across functions in a TU.
- `-fexperimental-lifetime-safety-tu-analysis`: Enables TU-wide analysis
  for better inference results.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LifetimeSafety.html. Licence: Apache-2.0 with LLVM exceptions.

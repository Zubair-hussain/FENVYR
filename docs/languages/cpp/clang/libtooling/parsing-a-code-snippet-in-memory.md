# LibTooling: Parsing a code snippet in memory

If you ever wanted to run a `FrontendAction` over some sample code, for
example to unit test parts of the Clang AST, `runToolOnCode` is what you
looked for. Let me give you an example:

```c++
#include "clang/Tooling/Tooling.h"

TEST(runToolOnCode, CanSyntaxCheckCode) {
  // runToolOnCode returns whether the action was correctly run over the
  // given code.
  EXPECT_TRUE(runToolOnCode(std::make_unique<clang::SyntaxOnlyAction>(), "class X {};"));
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LibTooling.html. Licence: Apache-2.0 with LLVM exceptions.

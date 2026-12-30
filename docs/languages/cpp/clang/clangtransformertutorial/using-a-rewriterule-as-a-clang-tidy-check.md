# Clang Transformer Tutorial: Using a RewriteRule as a clang-tidy check

Transformer supports executing a rewrite rule as a
[clang-tidy](https://clang.llvm.org/extra/clang-tidy/) check, with the class
`clang::tidy::utils::TransformerClangTidyCheck`. It is designed to require
minimal code in the definition. For example, given a rule
`MyCheckAsRewriteRule`, one can define a tidy check as follows:

```c++
class MyCheck : public TransformerClangTidyCheck {
 public:
  MyCheck(StringRef Name, ClangTidyContext *Context)
      : TransformerClangTidyCheck(MyCheckAsRewriteRule, Name, Context) {}
};
```

`TransformerClangTidyCheck` implements the virtual `registerMatchers` and
`check` methods based on your rule specification, so you don't need to implement
them yourself. If the rule needs to be configured based on the language options
and/or the clang-tidy configuration, it can be expressed as a function taking
these as parameters and (optionally) returning a `RewriteRule`. This would be
useful, for example, for our method-renaming rule, which is parameterized by the
original name and the target. For details, see
[clang-tools-extra/clang-tidy/utils/TransformerClangTidyCheck.h](https://github.com/llvm/llvm-project/blob/main/clang-tools-extra/clang-tidy/utils/TransformerClangTidyCheck.h)

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangTransformerTutorial.html. Licence: Apache-2.0 with LLVM exceptions.

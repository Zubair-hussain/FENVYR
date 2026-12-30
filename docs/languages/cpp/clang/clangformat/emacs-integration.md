# ClangFormat: Emacs Integration

Similar to the integration for `vim`, there is an integration for
`emacs`. It can be found at `clang/tools/clang-format/clang-format.el`
and used by adding this to your `.emacs`:

```common-lisp
(load "<path-to-clang>/tools/clang-format/clang-format.el")
(global-set-key [C-M-tab] 'clang-format-region)
```

This binds the function `clang-format-region` to C-M-tab, which then formats the
current line or selected region.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangFormat.html. Licence: Apache-2.0 with LLVM exceptions.

# Clang Language Extensions: ASM Goto with Output Constraints

Outputs may be used along any branches from the `asm goto` whether the
branches are taken or not.

Query for this feature with `__has_extension(gnu_asm_goto_with_outputs)`.

Prior to clang-16, the output may only be used safely when the indirect
branches are not taken. Query for this difference with
`__has_extension(gnu_asm_goto_with_outputs_full)`.

When using tied-outputs (i.e., outputs that are inputs and outputs, not just
outputs) with the `+r` constraint, there is a hidden input that's created
before the label, so numeric references to operands must account for that.

```c++
int foo(int x) {
    // %0 and %1 both refer to x
    // %l2 refers to err
    asm goto("# %0 %1 %l2" : "+r"(x) : : : err);
    return x;
  err:
    return -1;
}
```

This was changed to match GCC in clang-13; for better portability, symbolic
references can be used instead of numeric references.

```c++
int foo(int x) {
    asm goto("# %[x] %l[err]" : [x]"+r"(x) : : : err);
    return x;
  err:
    return -1;
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

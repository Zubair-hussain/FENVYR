# Language Specification for Blocks: Block Variable Declarations

A `variable with Block type` is declared using function
pointer style notation substituting `^` for `*`. The following are
valid Block variable declarations:

```c
void (^blockReturningVoidWithVoidArgument)(void);
int (^blockReturningIntWithIntAndCharArguments)(int, char);
void (^arrayOfTenBlocksReturningVoidWithIntArgument[10])(int);
```

Variadic `...` arguments are supported. [variadic.c] A Block that
takes no arguments must specify void in the argument list [voidarg.c].
An empty parameter list does not represent, as K&R provide, an
unspecified argument list. Note: both gcc and clang support K&R style
as a convenience.

A Block reference may be cast to a pointer of arbitrary type and vice
versa. [cast.c] A Block reference may not be dereferenced via the
pointer dereference operator `*`, and thus a Block's size may not be
computed at compile time. [sizeof.c]

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/BlockLanguageSpec.html. Licence: Apache-2.0 with LLVM exceptions.

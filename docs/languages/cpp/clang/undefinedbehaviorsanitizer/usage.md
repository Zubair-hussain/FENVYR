# UndefinedBehaviorSanitizer: Usage

Use `clang++` to compile and link your program with the `-fsanitize=undefined`
option. Make sure to use `clang++` (not `ld`) as a linker, so that your
executable is linked with proper UBSan runtime libraries, unless all enabled
checks use trap mode. You can use `clang` instead of `clang++` if you're
compiling/linking C code.

```console
% cat test.cc
int main(int argc, char **argv) {
  int k = 0x7fffffff;
  k += argc;
  return 0;
}
% clang++ -fsanitize=undefined test.cc
% ./a.out
test.cc:3:5: runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'
```

You can use `-fsanitize=...` and `-fno-sanitize=` to enable and disable one
check or one check group. For an individual check, the last option that enabling
or disabling it wins.

```console
# Enable all checks in the "undefined" group, but disable "alignment".
% clang -fsanitize=undefined -fno-sanitize=alignment a.c

# Enable just "alignment".
% clang -fsanitize=alignment a.c

# The same. -fno-sanitize=undefined nullifies the previous -fsanitize=undefined.
% clang -fsanitize=undefined -fno-sanitize=undefined -fsanitize=alignment a.c
```

For most checks (`checks`), the instrumented program prints
a verbose error report and continues execution upon a failed check.
You can use the following options to change the error reporting behavior:

- `-fno-sanitize-recover=...`: print a verbose error report and exit the program;
- `-fsanitize-trap=...`: execute a trap instruction (doesn't require UBSan
  run-time support). If the signal is not caught, the program will typically
  terminate due to a `SIGILL` or `SIGTRAP` signal.

For example:

```console
% clang++ -fsanitize=signed-integer-overflow,null,alignment -fno-sanitize-recover=null -fsanitize-trap=alignment a.cc
```

The program will continue execution after signed integer overflows, exit after
the first invalid use of a null pointer, and trap after the first use of misaligned
pointer.

```console
% clang++ -fsanitize=undefined -fsanitize-trap=all a.cc
```

All checks in the "undefined" group are put into trap mode. Since no check
needs run-time support, the UBSan run-time library it not linked. Note that
some other sanitizers also support trap mode and `-fsanitize-trap=all`
enables trap mode for them.

```console
% clang -fsanitize-trap=undefined -fsanitize-recover=all a.c
```

`-fsanitize-trap=` and `-fsanitize-recover=` are a no-op in the absence of
a `-fsanitize=` option. There is no unused command line option warning.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

# TypeSanitizer: Usage

Compile and link your program with `-fsanitize=type` flag. The
TypeSanitizer run-time library should be linked to the final executable, so
make sure to use ``clang`` (not ``ld``) for the final link step. To increase performance, you can optimise with ``-O1``.
Higher levels of optimization may result in certain strict type aliasing violations being optimized away
(perhaps leading to unintended behavior). This results in the instrumentation giving users false-negatives.
TypeSanitizer by default doesn't print the full stack trace in error messages. Use `TYSAN_OPTIONS=print_stacktrace=1`
to print the full trace. To get nicer stack traces in error messages add `-fno-omit-frame-pointer` and
`-g`. To get perfect stack traces you may need to disable inlining (just use `-O1`) and tail call elimination
(`-fno-optimize-sibling-calls`).

```console
% cat example_AliasViolation.c
int main(int argc, char **argv) {
  int x = 100;
  float *y = (float*)&x;
  *y += 2.0f;          // Strict aliasing violation
  return 0;
}

# Compile and link
% clang++ -g -fsanitize=type example_AliasViolation.c
```

The program will print an error message to `stderr` each time a strict aliasing violation is detected.
The program won't terminate, which will allow you to detect many strict aliasing violations in one
run.

```console
% ./a.out
==1375532==ERROR: TypeSanitizer: type-aliasing-violation on address 0x7ffeebf1a72c (pc 0x5b3b1145ff41 bp 0x7ffeebf1a660 sp 0x7ffeebf19e08 tid 1375532)
READ of size 4 at 0x7ffeebf1a72c with type float accesses an existing object of type int
    #0 0x5b3b1145ff40 in main example_AliasViolation.c:4:10

==1375532==ERROR: TypeSanitizer: type-aliasing-violation on address 0x7ffeebf1a72c (pc 0x5b3b1146008a bp 0x7ffeebf1a660 sp 0x7ffeebf19e08 tid 1375532)
WRITE of size 4 at 0x7ffeebf1a72c with type float accesses an existing object of type int
    #0 0x5b3b11460089 in main example_AliasViolation.c:4:10
```

### Error terminology

There are some terms that may appear in TypeSanitizer errors that are derived from
[TBAA Metadata](https://llvm.org/docs/LangRef.html#tbaa-metadata). This section hopes to provide a
brief dictionary of these terms.

- `omnipotent char`: This is a special type which can alias with anything. Its name comes from the C/C++
  type `char`.
- `type p[x]`: This signifies pointers to the type. `x` is the number of indirections to reach the final value.
  As an example, a pointer to a pointer to an integer would be `type p2 int`.

TypeSanitizer is still experimental. User-facing error messages should be improved in the future to remove
references to LLVM IR specific terms.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/TypeSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

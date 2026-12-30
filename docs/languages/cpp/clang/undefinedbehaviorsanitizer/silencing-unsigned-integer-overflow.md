# UndefinedBehaviorSanitizer: Silencing Unsigned Integer Overflow

To silence reports from unsigned integer overflow, you can set
`UBSAN_OPTIONS=silence_unsigned_overflow=1`. This feature, combined with
`-fsanitize-recover=unsigned-integer-overflow`, is particularly useful for
providing fuzzing signal without blowing up logs.

### Disabling instrumentation for common overflow patterns

There are certain overflow-dependent or overflow-prone code patterns which
produce a lot of noise for integer overflow/truncation sanitizers. Negated
unsigned constants, post-decrements in a while loop condition and simple
overflow checks are accepted and pervasive code patterns. However, the signal
received from sanitizers instrumenting these code patterns may be too noisy for
some projects. To disable instrumentation for these common patterns one should
use `-fsanitize-undefined-ignore-overflow-pattern=`.

Currently, this option supports three overflow-dependent code idioms:

`negated-unsigned-const`

```c++
/// -fsanitize-undefined-ignore-overflow-pattern=negated-unsigned-const
unsigned long foo = -1UL; // No longer causes a negation overflow warning
unsigned long bar = -2UL; // and so on...
```

`unsigned-post-decr-while`

```c++
/// -fsanitize-undefined-ignore-overflow-pattern=unsigned-post-decr-while
unsigned char count = 16;
while (count--) { /* ... */ } // No longer causes unsigned-integer-overflow sanitizer to trip
```

`add-signed-overflow-test,add-unsigned-overflow-test`

```c++
/// -fsanitize-undefined-ignore-overflow-pattern=add-(signed|unsigned)-overflow-test
if (base + offset < base) { /* ... */ } // The pattern of `a + b < a`, and other re-orderings,
                                        // won't be instrumented (signed or unsigned types)
```

Note: `add-signed-overflow-test` suppresses only the check for Undefined
Behavior. Eager Undefined Behavior optimizations are still possible. One may
remedy this with `-fwrapv` or `-fno-strict-overflow`.

You can enable all exclusions with
`-fsanitize-undefined-ignore-overflow-pattern=all` or disable all exclusions
with `-fsanitize-undefined-ignore-overflow-pattern=none`. If
`-fsanitize-undefined-ignore-overflow-pattern` is not specified `none` is
implied. Specifying `none` alongside other values also implies `none` as
`none` has precedence over other values -- including `all`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

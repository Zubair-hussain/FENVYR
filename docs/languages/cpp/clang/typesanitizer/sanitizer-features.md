# TypeSanitizer: Sanitizer features

### Instrumentation code inlining

By default TypeSanitizer inserts instrumentation through function calls. This may lead to a reduction in
runtime performance. `-fno-sanitize-type-outline-instrumentation` (default: `false`) forces all
code instrumentation to be inlined. This will increase the size of the generated code and compiler
overhead, but may improve the runtime performance of the resulting code.

### `__has_feature(type_sanitizer)`

In some cases one may need to execute different code depending on whether
TypeSanitizer is enabled.
`__has_feature` can be used for
this purpose.

```c
#if defined(__has_feature)
#  if __has_feature(type_sanitizer)
// code that builds only under TypeSanitizer
#  endif
#endif
```

### `__attribute__((no_sanitize("type")))`

Some code you may not want to be instrumented by TypeSanitizer. One may use the
function attribute `no_sanitize("type")` to disable instrumenting type aliasing.
It is possible, depending on what happens in non-instrumented code, that instrumented code
emits false-positives/ false-negatives. This attribute may not be supported by other
compilers, so we suggest to use it together with `__has_feature(type_sanitizer)`.

### `__attribute__((disable_sanitizer_instrumentation))`

The `disable_sanitizer_instrumentation` attribute can be applied to functions
to prevent all kinds of instrumentation. As a result, it may introduce false
positives and incorrect stack traces. Therefore, it should be used with care,
and only if absolutely required; for example for certain code that cannot
tolerate any instrumentation and resulting side-effects. This attribute
overrides `no_sanitize("type")`.

### Ignorelist

TypeSanitizer supports `src` and `fun` entity types in
`SanitizerSpecialCaseList`, that can be used to suppress aliasing
violation reports in the specified source files or functions. Like
with other methods of ignoring instrumentation, this can result in false
positives/ false-negatives.

### Runtime Options

Similar to other sanitizers, you can modify TypeSanitizers runtime behaviour by
using an environment variable. These flags should be provided as a colon separated
list. For example, `TYSAN_OPTIONS=print_stacktrace=1:halt_on_error=1`

- `print_stacktrace` when true will tell the sanitizer to emit more lengthy
  and detailed stack traces on error.
- `halt_on_error` when true will make the instrumented program abort after
  the first type violation detected.

### Limitations

- TypeSanitizer uses more real memory than a native run. It uses 8 bytes of
  shadow memory for each byte of user memory.
- There are transformation passes which run before TypeSanitizer. If these
  passes optimize out an aliasing violation, TypeSanitizer cannot catch it.
- Codebases that use unions and struct-initialized variables can see incorrect
  results, as TypeSanitizer doesn't yet instrument these reliably.
- Since Clang & LLVM's TBAA system is used to generate the checks used by the
  instrumentation, TypeSanitizer follows Clang & LLVM's rules for type aliasing.
  There may be situations where that disagrees with the standard. However this
  does at least mean that TypeSanitizer will catch any aliasing violations that
  would cause bugs when compiling with Clang & LLVM.
- TypeSanitizer cannot currently be run alongside other sanitizers such as
  AddressSanitizer or ThreadSanitizer.

### Current Status

TypeSanitizer is brand new, and still in development. There are some known
issues, especially in areas where Clang's emitted TBAA data isn't extensive
enough for TypeSanitizer's runtime.

We are actively working on enhancing the tool --- stay tuned. Any help,
issues, pull requests, ideas, is more than welcome. You can find the
[issue tracker here.](https://github.com/llvm/llvm-project/issues?q=is%3Aissue%20state%3Aopen%20TySan%20label%3Acompiler-rt%3Atysan)

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/TypeSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

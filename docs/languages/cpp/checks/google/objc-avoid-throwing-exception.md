# google-objc-avoid-throwing-exception

Finds `@throw` statements in Objective-C files.

For the same reason as the Google C++ style guide, we prefer not throwing
exceptions from Objective-C code.

The corresponding C++ style guide rule:
<https://google.github.io/styleguide/cppguide.html#Exceptions>

Instead, prefer passing in `NSError **` and return `BOOL` to indicate
success or failure.

A counterexample:

```objc
- (void)readFile {
  if ([self isError]) {
    @throw [NSException exceptionWithName:...];
  }
}
```

Instead, returning an error via `NSError **` is preferred:

```objc
- (BOOL)readFileWithError:(NSError **)error {
  if ([self isError]) {
    *error = [NSError errorWithDomain:...];
    return NO;
  }
  return YES;
}
```

The corresponding style guide rule:
<https://google.github.io/styleguide/objcguide.html#avoid-throwing-exceptions>

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/google/objc-avoid-throwing-exception.html. Licence: Apache-2.0 with LLVM exceptions.

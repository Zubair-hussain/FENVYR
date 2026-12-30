# FAQ and How to Deal with Common False Positives: Unlocalized String

Q: How do I tell the static analyzer that I don't care about a specific unlocalized string?

When the analyzer sees that an unlocalized string is passed to a method that will present that string to the user, it is going to produce a message similar to this one:

```none
User-facing text should use localized string macro
```

If your project deliberately uses unlocalized user-facing strings (for example, in a debugging UI that is never shown to users), you can suppress the analyzer warnings (and document your intent) with a function that just returns its input but is annotated to return a localized string:

```objc
__attribute__((annotate("returns_localized_nsstring")))
static inline NSString *LocalizationNotNeeded(NSString *s) {
  return s;
}
```

You can then call this function when creating your debugging UI:

```objc
[field setStringValue:LocalizationNotNeeded(@"Debug")];
```

Some projects may also find it useful to use NSLocalizedString but add "DNL" or "Do Not Localize" to the string contents as a convention:

```objc
UILabel *testLabel = [[UILabel alloc] init];
NSString *s = NSLocalizedString(@"Hello <Do Not Localize>", @"For debug purposes");
[testLabel setText:s];
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.

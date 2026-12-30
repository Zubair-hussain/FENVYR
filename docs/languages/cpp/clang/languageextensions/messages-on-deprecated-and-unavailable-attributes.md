# Clang Language Extensions: Messages on deprecated and unavailable Attributes

An optional string message can be added to the `deprecated` and
`unavailable` attributes. For example:

```c++
void explode(void) __attribute__((deprecated("extremely unsafe, use 'combust' instead!!!")));
```

If the deprecated or unavailable declaration is used, the message will be
incorporated into the appropriate diagnostic:

```none
harmless.c:4:3: warning: 'explode' is deprecated: extremely unsafe, use 'combust' instead!!!
      [-Wdeprecated-declarations]
  explode();
  ^
```

Query for this feature with
`__has_extension(attribute_deprecated_with_message)` and
`__has_extension(attribute_unavailable_with_message)`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

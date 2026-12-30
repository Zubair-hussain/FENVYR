# Objective-C Literals: NSNumber Literals

The framework class `NSNumber` is used to wrap scalar values inside
objects: signed and unsigned integers (`char`, `short`, `int`,
`long`, `long long`), floating point numbers (`float`,
`double`), and boolean values (`BOOL`, C++ `bool`). Scalar values
wrapped in objects are also known as *boxed* values.

In Objective-C, any character, numeric or boolean literal prefixed with
the `'@'` character will evaluate to a pointer to an `NSNumber`
object initialized with that value. C's type suffixes may be used to
control the size of numeric literals.

### Examples

The following program illustrates the rules for `NSNumber` literals:

```objc
void main(int argc, const char *argv[]) {
  // character literals.
  NSNumber *theLetterZ = @'Z';          // equivalent to [NSNumber numberWithChar:'Z']

  // integral literals.
  NSNumber *fortyTwo = @42;             // equivalent to [NSNumber numberWithInt:42]
  NSNumber *fortyTwoUnsigned = @42U;    // equivalent to [NSNumber numberWithUnsignedInt:42U]
  NSNumber *fortyTwoLong = @42L;        // equivalent to [NSNumber numberWithLong:42L]
  NSNumber *fortyTwoLongLong = @42LL;   // equivalent to [NSNumber numberWithLongLong:42LL]

  // floating point literals.
  NSNumber *piFloat = @3.141592654F;    // equivalent to [NSNumber numberWithFloat:3.141592654F]
  NSNumber *piDouble = @3.1415926535;   // equivalent to [NSNumber numberWithDouble:3.1415926535]

  // BOOL literals.
  NSNumber *yesNumber = @YES;           // equivalent to [NSNumber numberWithBool:YES]
  NSNumber *noNumber = @NO;             // equivalent to [NSNumber numberWithBool:NO]

#ifdef __cplusplus
  NSNumber *trueNumber = @true;         // equivalent to [NSNumber numberWithBool:(BOOL)true]
  NSNumber *falseNumber = @false;       // equivalent to [NSNumber numberWithBool:(BOOL)false]
#endif
}
```

### Discussion

NSNumber literals only support literal scalar values after the `'@'`.
Consequently, `@INT_MAX` works, but `@INT_MIN` does not, because
they are defined like this:

```objc
#define INT_MAX   2147483647  /* max value for an int */
#define INT_MIN   (-2147483647-1) /* min value for an int */
```

The definition of `INT_MIN` is not a simple literal, but a
parenthesized expression. Parenthesized expressions are supported using
the [boxed expression](#boxed-expressions) syntax, which is
described in the next section.

Because `NSNumber` does not currently support wrapping `long double`
values, the use of a `long double NSNumber` literal (e.g.
`@123.23L`) will be rejected by the compiler.

Previously, the `BOOL` type was simply a typedef for `signed char`,
and `YES` and `NO` were macros that expand to `(BOOL)1` and
`(BOOL)0` respectively. To support `@YES` and `@NO` expressions,
these macros are now defined using new language keywords in
`<objc/objc.h>`:

```objc
#if __has_feature(objc_bool)
#define YES             __objc_yes
#define NO              __objc_no
#else
#define YES             ((BOOL)1)
#define NO              ((BOOL)0)
#endif
```

The compiler implicitly converts `__objc_yes` and `__objc_no` to
`(BOOL)1` and `(BOOL)0`. The keywords are used to disambiguate
`BOOL` and integer literals.

Objective-C++ also supports `@true` and `@false` expressions, which
are equivalent to `@YES` and `@NO`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ObjectiveCLiterals.html. Licence: Apache-2.0 with LLVM exceptions.

# Source Annotations: Mac OS X API Annotations

### Cocoa & Core Foundation Memory Management Annotations

The analyzer supports the proper management of retain counts for
both Cocoa and Core Foundation objects. This checking is largely based on
enforcing Cocoa and Core Foundation naming conventions for Objective-C methods
(Cocoa) and C functions (Core Foundation). Not strictly following these
conventions can cause the analyzer to miss bugs or flag false positives.

One can educate the analyzer (and others who read your code) about methods or
functions that deviate from the Cocoa and Core Foundation conventions using the
attributes described here. However, you should consider using proper naming
conventions or the [objc_method_family](../../AttributeReference.md#objc-method-family)
attribute, if applicable.

#### Attribute 'ns_returns_retained' (Clang-specific)

The GCC-style (Clang-specific) attribute 'ns_returns_retained' allows one to
annotate an Objective-C method or C function as returning a retained Cocoa
object that the caller is responsible for releasing (via sending a
`release` message to the object). The Foundation framework defines a
macro `NS_RETURNS_RETAINED` that is functionally equivalent to the
one shown below.

**Placing on Objective-C methods**: For Objective-C methods, this
annotation essentially tells the analyzer to treat the method as if its name
begins with "alloc" or "new" or contains the word
"copy".

**Placing on C functions**: For C functions returning Cocoa objects, the
analyzer typically does not make any assumptions about whether or not the object
is returned retained. Explicitly adding the 'ns_returns_retained' attribute to C
functions allows the analyzer to perform extra checking.

**Example**

```objc
#import <Foundation/Foundation.h>;

#ifndef __has_feature      // Optional.
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef NS_RETURNS_RETAINED
#if __has_feature(attribute_ns_returns_retained)
#define NS_RETURNS_RETAINED __attribute__((ns_returns_retained))
#else
#define NS_RETURNS_RETAINED
#endif
#endif

@interface MyClass : NSObject {}
- (NSString*) returnsRetained NS_RETURNS_RETAINED;
- (NSString*) alsoReturnsRetained;
@end

@implementation MyClass
- (NSString*) returnsRetained {
  return [[NSString alloc] initWithCString:"no leak here"];
}
- (NSString*) alsoReturnsRetained {
  return [[NSString alloc] initWithCString:"flag a leak"];
}
@end
```

Running `scan-build` on this source file produces the following output:

#### Attribute 'ns_returns_not_retained' (Clang-specific)

The 'ns_returns_not_retained' attribute is the complement of
'[ns_returns_retained](#attribute-ns-returns-retained-clang-specific)'. Where a function or method may appear to obey the
Cocoa conventions and return a retained Cocoa object, this attribute can be
used to indicate that the object reference returned should not be considered as
an "owning" reference being returned to the caller. The Foundation
framework defines a macro `NS_RETURNS_NOT_RETAINED` that is functionally
equivalent to the one shown below.

Usage is identical to [ns_returns_retained](#attribute-ns-returns-retained-clang-specific). When using the
attribute, be sure to declare it within the proper macro that checks for
its availability, as it is not available in earlier versions of the analyzer:

```objc

#ifndef __has_feature      // Optional.
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef NS_RETURNS_NOT_RETAINED
#if __has_feature(attribute_ns_returns_not_retained)
#define NS_RETURNS_NOT_RETAINED __attribute__((ns_returns_not_retained))
#else
#define NS_RETURNS_NOT_RETAINED
#endif
#endif
```

#### Attribute 'cf_returns_retained' (Clang-specific)

The GCC-style (Clang-specific) attribute 'cf_returns_retained' allows one to
annotate an Objective-C method or C function as returning a retained Core
Foundation object that the caller is responsible for releasing. The
CoreFoundation framework defines a macro `CF_RETURNS_RETAINED` that is
functionally equivalent to the one shown below.

**Placing on Objective-C methods**: With respect to Objective-C methods.,
this attribute is identical in its behavior and usage to 'ns_returns_retained'
except for the distinction of returning a Core Foundation object instead of a
Cocoa object.

This distinction is important for the following reason: as Core Foundation is a
C API, the analyzer cannot always tell that a pointer return value refers to a
Core Foundation object. In contrast, it is trivial for the analyzer to
recognize if a pointer refers to a Cocoa object (given the Objective-C type
system).

**Placing on C functions**: When placing the attribute
'cf_returns_retained' on the declarations of C functions, the analyzer
interprets the function as:

1. Returning a Core Foundation Object
2. Treating the function as if it its name contained the keywords
   "create" or "copy". This means the returned object as a
   +1 retain count that must be released by the caller, either by sending a
   `release` message (via toll-free bridging to an Objective-C object
   pointer), or calling `CFRelease` or a similar function.

**Example**

```objc

#import <Cocoa/Cocoa.h>

#ifndef __has_feature      // Optional.
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef CF_RETURNS_RETAINED
#if __has_feature(attribute_cf_returns_retained)
#define CF_RETURNS_RETAINED __attribute__((cf_returns_retained))
#else
#define CF_RETURNS_RETAINED
#endif
#endif

@interface MyClass : NSObject {}
- (NSDate*) returnsCFRetained CF_RETURNS_RETAINED;
- (NSDate*) alsoReturnsRetained;
- (NSDate*) returnsNSRetained NS_RETURNS_RETAINED;
@end

CF_RETURNS_RETAINED
CFDateRef returnsRetainedCFDate()  {
  return CFDateCreate(0, CFAbsoluteTimeGetCurrent());
}

@implementation MyClass
- (NSDate*) returnsCFRetained {
  return (NSDate*) returnsRetainedCFDate(); // No leak.
}

- (NSDate*) alsoReturnsRetained {
  return (NSDate*) returnsRetainedCFDate(); // Always report a leak.
}

- (NSDate*) returnsNSRetained {
  return (NSDate*) returnsRetainedCFDate(); // Report a leak when using GC.
}
@end
```

Running `scan-build` on this example produces the following output:

#### Attribute 'cf_returns_not_retained' (Clang-specific)

The 'cf_returns_not_retained' attribute is the complement of
'[cf_returns_retained](#attribute-cf-returns-retained-clang-specific)'. Where a function or method may appear to obey the
Core Foundation or Cocoa conventions and return a retained Core Foundation
object, this attribute can be used to indicate that the object reference
returned should not be considered as an "owning" reference being
returned to the caller. The CoreFoundation framework defines a macro
**`CF_RETURNS_NOT_RETAINED`** that is functionally equivalent to the one
shown below.

Usage is identical to [cf_returns_retained](#attribute-cf-returns-retained-clang-specific). When using the attribute, be sure
to declare it within the proper macro that checks for its availability, as it
is not available in earlier versions of the analyzer:

```objc

#ifndef __has_feature      // Optional.
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef CF_RETURNS_NOT_RETAINED
#if __has_feature(attribute_cf_returns_not_retained)
#define CF_RETURNS_NOT_RETAINED __attribute__((cf_returns_not_retained))
#else
#define CF_RETURNS_NOT_RETAINED
#endif
#endif
```

#### Attribute 'ns_consumed' (Clang-specific)

The 'ns_consumed' attribute can be placed on a specific parameter in either
the declaration of a function or an Objective-C method. It indicates to the
static analyzer that a `release` message is implicitly sent to the
parameter upon completion of the call to the given function or method. The
Foundation framework defines a macro `NS_RELEASES_ARGUMENT` that
is functionally equivalent to the `NS_CONSUMED` macro shown below.

**Example**

```objc

#ifndef __has_feature      // Optional.
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef NS_CONSUMED
#if __has_feature(attribute_ns_consumed)
#define NS_CONSUMED __attribute__((ns_consumed))
#else
#define NS_CONSUMED
#endif
#endif

void consume_ns(id NS_CONSUMED x);

void test() {
  id x = [[NSObject alloc] init];
  consume_ns(x); // No leak!
}

@interface Foo : NSObject
+ (void) releaseArg:(id) NS_CONSUMED x;
+ (void) releaseSecondArg:(id)x second:(id) NS_CONSUMED y;
@end

void test_method() {
  id x = [[NSObject alloc] init];
  [Foo releaseArg:x]; // No leak!
}

void test_method2() {
  id a = [[NSObject alloc] init];
  id b = [[NSObject alloc] init];
  [Foo releaseSecondArg:a second:b]; // 'a' is leaked, but 'b' is released.
}
```

#### Attribute 'cf_consumed' (Clang-specific)

The 'cf_consumed' attribute is practically identical to [ns_consumed](#attribute-ns-consumed-clang-specific). The
attribute can be placed on a specific parameter in either the declaration of a
function or an Objective-C method. It indicates to the static analyzer that the
object reference is implicitly passed to a call to `CFRelease` upon
completion of the call to the given function or method. The CoreFoundation
framework defines a macro `CF_RELEASES_ARGUMENT` that is functionally
equivalent to the `CF_CONSUMED` macro shown below.

Operationally this attribute is nearly identical to 'ns_consumed'.

**Example**

```objc

#ifndef __has_feature      // Optional.
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef CF_CONSUMED
#if __has_feature(attribute_cf_consumed)
#define CF_CONSUMED __attribute__((cf_consumed))
#else
#define CF_CONSUMED
#endif
#endif

void consume_cf(id CF_CONSUMED x);
void consume_CFDate(CFDateRef CF_CONSUMED x);

void test() {
  id x = [[NSObject alloc] init];
  consume_cf(x); // No leak!
}

void test2() {
  CFDateRef date = CFDateCreate(0, CFAbsoluteTimeGetCurrent());
  consume_CFDate(date); // No leak, including under GC!

}

@interface Foo : NSObject
+ (void) releaseArg:(CFDateRef) CF_CONSUMED x;
@end

void test_method() {
  CFDateRef date = CFDateCreate(0, CFAbsoluteTimeGetCurrent());
  [Foo releaseArg:date]; // No leak!
}
```

#### Attribute 'ns_consumes_self' (Clang-specific)

The 'ns_consumes_self' attribute can be placed only on an Objective-C method
declaration. It indicates that the receiver of the message is
"consumed" (a single reference count decremented) after the message
is sent. This matches the semantics of all "init" methods.

One use of this attribute is declare your own init-like methods that do not
follow the standard Cocoa naming conventions.

**Example**

```objc
#ifndef __has_feature
#define __has_feature(x) 0 // Compatibility with non-clang compilers.
#endif

#ifndef NS_CONSUMES_SELF
#if __has_feature((attribute_ns_consumes_self))
#define NS_CONSUMES_SELF __attribute__((ns_consumes_self))
#else
#define NS_CONSUMES_SELF
#endif
#endif

@interface MyClass : NSObject
- initWith:(MyClass *)x;
- nonstandardInitWith:(MyClass *)x NS_CONSUMES_SELF NS_RETURNS_RETAINED;
@end
```

In this example, `-nonstandardInitWith:` has the same ownership
semantics as the init method `-initWith:`. The static analyzer will
observe that the method consumes the receiver, and then returns an object with
a +1 retain count.

The Foundation framework defines a macro `NS_REPLACES_RECEIVER` which is
functionally equivalent to the combination of `NS_CONSUMES_SELF` and
`NS_RETURNS_RETAINED` shown above.

### Libkern Memory Management Annotations

[Libkern](https://developer.apple.com/documentation/kernel/osobject?language=objc)
requires developers to inherit all heap allocated objects from `OSObject` and
to perform manual reference counting. The reference counting model is very
similar to MRR (manual retain-release) mode in
[Objective-C](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/MemoryMgmt/Articles/mmRules.html)
or to CoreFoundation reference counting.
Freshly-allocated objects start with a reference count of 1, and calls to
`retain` increment it, while calls to `release` decrement it. The object is
deallocated whenever its reference count reaches zero.

Manually incrementing and decrementing reference counts is error-prone:
over-retains lead to leaks, and over-releases lead to uses-after-free.
The analyzer can help the programmer to check for unbalanced
retain/release calls.

The reference count checking is based on the principle of *locality*: it should
be possible to establish correctness (lack of leaks/uses after free) by looking
at each function body, and the declarations (not the definitions) of all the
functions it interacts with.

In order to support such reasoning, it should be possible to *summarize* the
behavior of each function, with respect to reference count of its returned
values and attributes.

By default, the following summaries are assumed:

- All functions starting with `get` or `Get`, unless they are returning
  subclasses of `OSIterator`, are assumed to be returning at +0. That is, the
  caller has no reference count *obligations* with respect to the reference
  count of the returned object and should leave it untouched.
- All other functions are assumed to return at +1. That is, the caller has an
  *obligation* to release such objects.
- Functions are assumed not to change the reference count of their parameters,
  including the implicit `this` parameter.

These summaries can be overridden with the following
`attributes`:

#### Attribute 'os_returns_retained'

The `os_returns_retained` attribute (accessed through the macro
`LIBKERN_RETURNS_RETAINED`) plays a role identical to [ns_returns_retained](#attribute-ns-returns-retained-clang-specific)
for functions returning `OSObject` subclasses. The attribute indicates that
it is a callers responsibility to release the returned object.

#### Attribute 'os_returns_not_retained'

The `os_returns_not_retained` attribute (accessed through the macro
`LIBKERN_RETURNS_NOT_RETAINED`) plays a role identical to
[ns_returns_not_retained](#attribute-ns-returns-not-retained-clang-specific) for functions returning `OSObject` subclasses. The
attribute indicates that the caller should not change the retain count of the
returned object.

**Example**

```objc

class MyClass {
  OSObject *f;
  LIBKERN_RETURNS_NOT_RETAINED OSObject *myFieldGetter();
}

// Note that the annotation only has to be applied to the function declaration.
OSObject * MyClass::myFieldGetter() {
  return f;
}
```

#### Attribute 'os_consumed'

Similarly to [ns_consumed](#attribute-ns-consumed-clang-specific) attribute, `os_consumed` (accessed through
`LIBKERN_CONSUMED`) attribute, applied to a parameter, indicates that the
call to the function *consumes* the parameter: the callee should either release
it or store it and release it in the destructor, while the caller should assume
one is subtracted from the reference count after the call.

```objc
IOReturn addToList(LIBKERN_CONSUMED IOPMinformee *newInformee);
```

#### Attribute 'os_consumes_this'

Similarly to [ns_consumes_self](#attribute-ns-consumes-self-clang-specific), the `os_consumes_self` attribute indicates
that the method call *consumes* the implicit `this` argument: the caller
should assume one was subtracted from the reference count of the object after
the call, and the callee has on obligation to either release the argument, or
store it and eventually release it in the destructor.

```objc
void addThisToList(OSArray *givenList) LIBKERN_CONSUMES_THIS;
```

#### Out Parameters

A function can also return an object to a caller by a means of an out parameter
(a pointer-to-OSObject-pointer is passed, and a callee writes a pointer to an
object into an argument). Currently the analyzer does not track unannotated out
parameters by default, but with annotations we distinguish four separate cases:

**1. Non-retained out parameters**, identified using
`LIBKERN_RETURNS_NOT_RETAINED` applied to parameters, e.g.:

```objc
void getterViaOutParam(LIBKERN_RETURNS_NOT_RETAINED OSObject **obj)
```

Such functions write a non-retained object into an out parameter, and the
caller has no further obligations.

**2. Retained out parameters**, identified using `LIBKERN_RETURNS_RETAINED`:

```objc
void getterViaOutParam(LIBKERN_RETURNS_NOT_RETAINED OSObject **obj)
```

In such cases a retained object is written into an out parameter, which the caller has then to release in order to avoid a leak.

These two cases are simple - but in practice a functions returning an
out-parameter usually also return a return code, and then an out parameter may
or may not be written, which conditionally depends on the exit code, e.g.:

```objc
bool maybeCreateObject(LIBKERN_RETURNS_RETAINED OSObject **obj);
```

For such functions, the usual semantics is that an object is written into on "success", and not written into on "failure".

For `LIBKERN_RETURNS_RETAINED` we assume the following definition of
success:

- For functions returning `OSReturn` or `IOReturn` (any typedef to
  `kern_return_t`) success is defined as having an output of zero
  (`kIOReturnSuccess` is zero).
- For all others, success is non-zero (e.g. non-nullptr for pointers)

**3. Retained out parameters on zero return** The annotation
`LIBKERN_RETURNS_RETAINED_ON_ZERO` states that a retained object is written
into if and only if the function returns a zero value:

```objc
bool OSUnserializeXML(void *data, LIBKERN_RETURNS_RETAINED_ON_ZERO OSString **errString);
```

Then the caller has to release an object if the function has returned zero.

**4. Retained out parameters on non-zero return** Similarly,
`LIBKERN_RETURNS_RETAINED_ON_NONZERO` specifies that a retained object is
written into the parameter if and only if the function has returned a non-zero
value.

Note that for non-retained out parameters conditionals do not matter, as the
caller has no obligations regardless of whether an object is written into or
not.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/Annotations.html. Licence: Apache-2.0 with LLVM exceptions.

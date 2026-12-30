# Clang Language Extensions: Objective-C Features

### Related result types

According to Cocoa conventions, Objective-C methods with certain names
("`init`", "`alloc`", etc.) always return objects that are an instance of
the receiving class's type. Such methods are said to have a "related result
type", meaning that a message send to one of these methods will have the same
static type as an instance of the receiver class. For example, given the
following classes:

```objc
@interface NSObject
+ (id)alloc;
- (id)init;
@end

@interface NSArray : NSObject
@end
```

and this common initialization pattern

```objc
NSArray *array = [[NSArray alloc] init];
```

the type of the expression `[NSArray alloc]` is `NSArray*` because
`alloc` implicitly has a related result type. Similarly, the type of the
expression `[[NSArray alloc] init]` is `NSArray*`, since `init` has a
related result type and its receiver is known to have the type `NSArray *`.
If neither `alloc` nor `init` had a related result type, the expressions
would have had type `id`, as declared in the method signature.

A method with a related result type can be declared by using the type
`instancetype` as its result type. `instancetype` is a contextual keyword
that is only permitted in the result type of an Objective-C method, e.g.

```objc
@interface A
+ (instancetype)constructAnA;
@end
```

The related result type can also be inferred for some methods. To determine
whether a method has an inferred related result type, the first word in the
camel-case selector (e.g., "`init`" in "`initWithObjects`") is considered,
and the method will have a related result type if its return type is compatible
with the type of its class and if:

- the first word is "`alloc`" or "`new`", and the method is a class method,
  or
- the first word is "`autorelease`", "`init`", "`retain`", or "`self`",
  and the method is an instance method.

If a method with a related result type is overridden by a subclass method, the
subclass method must also return a type that is compatible with the subclass
type. For example:

```objc
@interface NSString : NSObject
- (NSUnrelated *)init; // incorrect usage: NSUnrelated is not NSString or a superclass of NSString
@end
```

Related result types only affect the type of a message send or property access
via the given method. In all other respects, a method with a related result
type is treated the same way as method that returns `id`.

Use `__has_feature(objc_instancetype)` to determine whether the
`instancetype` contextual keyword is available.

### Automatic reference counting

Clang provides support for `automated reference counting` in Objective-C, which eliminates the need
for manual `retain`/`release`/`autorelease` message sends. There are three
feature macros associated with automatic reference counting:
`__has_feature(objc_arc)` indicates the availability of automated reference
counting in general, while `__has_feature(objc_arc_weak)` indicates that
automated reference counting also includes support for `__weak` pointers to
Objective-C objects. `__has_feature(objc_arc_fields)` indicates that C structs
are allowed to have fields that are pointers to Objective-C objects managed by
automatic reference counting.

### Weak references

Clang supports ARC-style weak and unsafe references in Objective-C even
outside of ARC mode. Weak references must be explicitly enabled with
the `-fobjc-weak` option; use `__has_feature((objc_arc_weak))`
to test whether they are enabled. Unsafe references are enabled
unconditionally. ARC-style weak and unsafe references cannot be used
when Objective-C garbage collection is enabled.

Except as noted below, the language rules for the `__weak` and
`__unsafe_unretained` qualifiers (and the `weak` and
`unsafe_unretained` property attributes) are just as laid out
in the `ARC specification`.
In particular, note that some classes do not support forming weak
references to their instances, and note that special care must be
taken when storing weak references in memory where initialization
and deinitialization are outside the responsibility of the compiler
(such as in `malloc`-ed memory).

Loading from a `__weak` variable always implicitly retains the
loaded value. In non-ARC modes, this retain is normally balanced
by an implicit autorelease. This autorelease can be suppressed
by performing the load in the receiver position of a `-retain`
message send (e.g., `[weakReference retain]`); note that this performs
only a single retain (the retain done when primitively loading from
the weak reference).

For the most part, `__unsafe_unretained` in non-ARC modes is just the
default behavior of variables and therefore is not needed. However,
it does have an effect on the semantics of block captures: normally,
copying a block which captures an Objective-C object or block pointer
causes the captured pointer to be retained or copied, respectively,
but that behavior is suppressed when the captured variable is qualified
with `__unsafe_unretained`.

Note that the `__weak` qualifier formerly meant the GC qualifier in
all non-ARC modes and was silently ignored outside of GC modes. It now
means the ARC-style qualifier in all non-GC modes and is no longer
allowed if not enabled by either `-fobjc-arc` or `-fobjc-weak`.
It is expected that `-fobjc-weak` will eventually be enabled by default
in all non-GC Objective-C modes.

### Enumerations with a fixed underlying type

Clang provides support for C++11 enumerations with a fixed underlying type
within Objective-C and C [prior to C23](https://open-std.org/JTC1/SC22/WG14/www/docs/n3030.htm). For example, one can write an enumeration type as:

```c++
typedef enum : unsigned char { Red, Green, Blue } Color;
```

This specifies that the underlying type, which is used to store the enumeration
value, is `unsigned char`.

Use `__has_feature(objc_fixed_enum)` to determine whether support for fixed
underlying types is available in Objective-C.

Use `__has_extension(c_fixed_enum)` to determine whether support for fixed
underlying types is available in C prior to C23. This will also report `true` in C23
and later modes as the functionality is available even if it's not an extension in
those modes.

Use `__has_feature(c_fixed_enum)` to determine whether support for fixed
underlying types is available in C23 and later.

### Enumerations with no enumerators

Clang provides support for Microsoft extensions to support enumerations with no enumerators.

```c++
typedef enum empty { } A;
```

### Microsoft Anonymous Structs and Unions

Clang provides support for a Microsoft extension that allows use of named struct or union types to
declare anonymous members inside another struct or union, making their fields directly accessible
from the enclosing type.

For example, consider the following code:

```c
struct Inner {
    int x;
    int y;
};

struct Outer {
    struct Inner;  /* Microsoft extension: named anonymous struct member */
};

void f(struct Outer *o) {
    o->x = 1;      /* accesses x member of anonymous member of type Inner directly */
    o->y = 1;      /* accesses x member of anonymous member of type Inner directly */
}
```

Without this extension, such declarations generate a warning that the declaration does not
declare anything, the associated member names are not available for access, and the layout
of types containing such declarations are affected accordingly.

This extension can be controlled independently of other Microsoft extensions:

`-fms-anonymous-structs`
: Enable named anonymous struct/union support

`-fno-ms-anonymous-structs`
: Disable anonymous struct/union support

This extension is also **implicitly enabled** when either of the following options is used:

- `-fms-extensions`
- `-fms-compatibility`

When multiple controlling options are specified, the last option on the command line takes
precedence.

### Interoperability with C++11 lambdas

Clang provides interoperability between C++11 lambdas and blocks-based APIs, by
permitting a lambda to be implicitly converted to a block pointer with the
corresponding signature. For example, consider an API such as `NSArray`'s
array-sorting method:

```objc
- (NSArray *)sortedArrayUsingComparator:(NSComparator)cmptr;
```

`NSComparator` is simply a typedef for the block pointer `NSComparisonResult
(^)(id, id)`, and parameters of this type are generally provided with block
literals as arguments. However, one can also use a C++11 lambda so long as it
provides the same signature (in this case, accepting two parameters of type
`id` and returning an `NSComparisonResult`):

```objc
NSArray *array = @[@"string 1", @"string 21", @"string 12", @"String 11",
                   @"String 02"];
const NSStringCompareOptions comparisonOptions
  = NSCaseInsensitiveSearch | NSNumericSearch |
    NSWidthInsensitiveSearch | NSForcedOrderingSearch;
NSLocale *currentLocale = [NSLocale currentLocale];
NSArray *sorted
  = [array sortedArrayUsingComparator:[=](id s1, id s2) -> NSComparisonResult {
             NSRange string1Range = NSMakeRange(0, [s1 length]);
             return [s1 compare:s2 options:comparisonOptions
             range:string1Range locale:currentLocale];
     }];
NSLog(@"sorted: %@", sorted);
```

This code relies on an implicit conversion from the type of the lambda
expression (an unnamed, local class type called the *closure type*) to the
corresponding block pointer type. The conversion itself is expressed by a
conversion operator in that closure type that produces a block pointer with the
same signature as the lambda itself, e.g.,

```objc
operator NSComparisonResult (^)(id, id)() const;
```

This conversion function returns a new block that simply forwards the two
parameters to the lambda object (which it captures by copy), then returns the
result. The returned block is first copied (with `Block_copy`) and then
autoreleased. As an optimization, if a lambda expression is immediately
converted to a block pointer (as in the first example, above), then the block
is not copied and autoreleased: rather, it is given the same lifetime as a
block literal written at that point in the program, which avoids the overhead
of copying a block to the heap in the common case.

The conversion from a lambda to a block pointer is only available in
Objective-C++, and not in C++ with blocks, due to its use of Objective-C memory
management (autorelease).

### Object Literals and Subscripting

Clang provides support for `Object Literals and Subscripting` in Objective-C, which simplifies common Objective-C
programming patterns, makes programs more concise, and improves the safety of
container creation. There are several feature macros associated with object
literals and subscripting: `__has_feature(objc_array_literals)` tests the
availability of array literals; `__has_feature(objc_dictionary_literals)`
tests the availability of dictionary literals; `objc_constant_literals`
tests the availability of having number, array, and dictionary literals
emitted at compile time; `__has_feature(objc_subscripting)` tests the availability of object
subscripting.

### Objective-C Autosynthesis of Properties

Clang provides support for autosynthesis of declared properties. Using this
feature, clang provides default synthesis of those properties not declared
@dynamic and not having user-provided backing getter and setter methods.
`__has_feature(objc_default_synthesize_properties)` checks for availability
of this feature in version of clang being used.

### Objective-C retaining behavior attributes

In Objective-C, functions and methods are generally assumed to follow the
[Cocoa Memory Management](https://developer.apple.com/library/mac/#documentation/Cocoa/Conceptual/MemoryMgmt/Articles/mmRules.html)
conventions for ownership of object arguments and
return values. However, there are exceptions, and so Clang provides attributes
to allow these exceptions to be documented. These are used by ARC and the
[static analyzer](https://clang-analyzer.llvm.org) Some exceptions may be
better described using the `objc_method_family` attribute instead.

**Usage**: The `ns_returns_retained`, `ns_returns_not_retained`,
`ns_returns_autoreleased`, `cf_returns_retained`, and
`cf_returns_not_retained` attributes can be placed on methods and functions
that return Objective-C or CoreFoundation objects. They are commonly placed at
the end of a function prototype or method declaration:

```objc
id foo() __attribute__((ns_returns_retained));

- (NSString *)bar:(int)x __attribute__((ns_returns_retained));
```

The `*_returns_retained` attributes specify that the returned object has a +1
retain count. The `*_returns_not_retained` attributes specify that the return
object has a +0 retain count, even if the normal convention for its selector
would be +1. `ns_returns_autoreleased` specifies that the returned object is
+0, but is guaranteed to live at least as long as the next flush of an
autorelease pool.

**Usage**: The `ns_consumed` and `cf_consumed` attributes can be placed on
a parameter declaration; they specify that the argument is expected to have a
+1 retain count, which will be balanced in some way by the function or method.
The `ns_consumes_self` attribute can only be placed on an Objective-C
method; it specifies that the method expects its `self` parameter to have a
+1 retain count, which it will balance in some way.

```objc
void foo(__attribute__((ns_consumed)) NSString *string);

- (void) bar __attribute__((ns_consumes_self));
- (void) baz:(id) __attribute__((ns_consumed)) x;
```

Further examples of these attributes are available in the static analyzer's
`list of annotations for analysis`.

Query for these features with `__has_attribute(ns_consumed)`,
`__has_attribute(ns_returns_retained)`, etc.

### Objective-C @available

It is possible to use the newest SDK but still build a program that can run on
older versions of macOS and iOS by passing `-mmacos-version-min=` /
`-miphoneos-version-min=`.

Before LLVM 5.0, when calling a function that exists only in the OS that's
newer than the target OS (as determined by the minimum deployment version),
programmers had to carefully check if the function exists at runtime, using
null checks for weakly-linked C functions, `+class` for Objective-C classes,
and `-respondsToSelector:` or `+instancesRespondToSelector:` for
Objective-C methods. If such a check was missed, the program would compile
fine, run fine on newer systems, but crash on older systems.

As of LLVM 5.0, `-Wunguarded-availability` uses the [availability attributes](AttributeReference.md#availability) together
with the new `@available()` keyword to assist with this issue.
When a method that's introduced in the OS newer than the target OS is called, a
-Wunguarded-availability warning is emitted if that call is not guarded:

```objc
void my_fun(NSSomeClass* var) {
  // If fancyNewMethod was added in e.g., macOS 10.12, but the code is
  // built with -mmacos-version-min=10.11, then this unconditional call
  // will emit a -Wunguarded-availability warning:
  [var fancyNewMethod];
}
```

To fix the warning and to avoid the crash on macOS 10.11, wrap it in
`if(@available())`:

```objc
void my_fun(NSSomeClass* var) {
  if (@available(macOS 10.12, *)) {
    [var fancyNewMethod];
  } else {
    // Put fallback behavior for old macOS versions (and for non-mac
    // platforms) here.
  }
}
```

The `*` is required and means that platforms not explicitly listed will take
the true branch, and the compiler will emit `-Wunguarded-availability`
warnings for unlisted platforms based on those platform's deployment target.
More than one platform can be listed in `@available()`:

```objc
void my_fun(NSSomeClass* var) {
  if (@available(macOS 10.12, iOS 10, *)) {
    [var fancyNewMethod];
  }
}
```

If the caller of `my_fun()` already checks that `my_fun()` is only called
on 10.12, then add an [availability attribute](AttributeReference.md#availability) to it,
which will also suppress the warning and require that calls to my_fun() are
checked:

```objc
API_AVAILABLE(macos(10.12)) void my_fun(NSSomeClass* var) {
  [var fancyNewMethod];  // Now ok.
}
```

`@available()` is only available in Objective-C code. To use the feature
in C and C++ code, use the `__builtin_available()` spelling instead.

If existing code uses null checks or `-respondsToSelector:`, it should
be changed to use `@available()` (or `__builtin_available`) instead.

`-Wunguarded-availability` is disabled by default, but
`-Wunguarded-availability-new`, which only emits this warning for APIs
that have been introduced in macOS >= 10.13, iOS >= 11, watchOS >= 4 and
tvOS >= 11, is enabled by default.

### Objective-C++ ABI: protocol-qualifier mangling of parameters

Starting with LLVM 3.4, Clang produces a new mangling for parameters whose
type is a qualified-`id` (e.g., `id<Foo>`). This mangling allows such
parameters to be differentiated from those with the regular unqualified `id`
type.

This was a non-backward compatible mangling change to the ABI. This change
allows proper overloading, and also prevents mangling conflicts with template
parameters of protocol-qualified type.

Query the presence of this new mangling with
`__has_feature(objc_protocol_qualifier_mangling)`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.

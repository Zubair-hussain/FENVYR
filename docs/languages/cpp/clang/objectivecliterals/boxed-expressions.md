# Objective-C Literals: Boxed Expressions

Objective-C provides a new syntax for boxing C expressions:

```objc
@( <expression> )
```

Expressions of scalar (numeric, enumerated, BOOL), C string pointer
and some C structures (via NSValue) are supported:

```objc
// numbers.
NSNumber *smallestInt = @(-INT_MAX - 1);  // [NSNumber numberWithInt:(-INT_MAX - 1)]
NSNumber *piOverTwo = @(M_PI / 2);        // [NSNumber numberWithDouble:(M_PI / 2)]

// enumerated types.
typedef enum { Red, Green, Blue } Color;
NSNumber *favoriteColor = @(Green);       // [NSNumber numberWithInt:((int)Green)]

// strings.
NSString *path = @(getenv("PATH"));       // [NSString stringWithUTF8String:(getenv("PATH"))]
NSArray *pathComponents = [path componentsSeparatedByString:@":"];

// structs.
NSValue *center = @(view.center);         // Point p = view.center;
                                          // [NSValue valueWithBytes:&p objCType:@encode(Point)];
NSValue *frame = @(view.frame);           // Rect r = view.frame;
                                          // [NSValue valueWithBytes:&r objCType:@encode(Rect)];
```

### Boxed Enums

Cocoa frameworks frequently define constant values using *enums.*
Although enum values are integral, they may not be used directly as
boxed literals (this avoids conflicts with future `'@'`-prefixed
Objective-C keywords). Instead, an enum value must be placed inside a
boxed expression. The following example demonstrates configuring an
`AVAudioRecorder` using a dictionary that contains a boxed enumeration
value:

```objc
enum {
  AVAudioQualityMin = 0,
  AVAudioQualityLow = 0x20,
  AVAudioQualityMedium = 0x40,
  AVAudioQualityHigh = 0x60,
  AVAudioQualityMax = 0x7F
};

- (AVAudioRecorder *)recordToFile:(NSURL *)fileURL {
  NSDictionary *settings = @{ AVEncoderAudioQualityKey : @(AVAudioQualityMax) };
  return [[AVAudioRecorder alloc] initWithURL:fileURL settings:settings error:NULL];
}
```

The expression `@(AVAudioQualityMax)` converts `AVAudioQualityMax`
to an integer type, and boxes the value accordingly. If the enum has a
`fixed underlying type` as in:

```objc
typedef enum : unsigned char { Red, Green, Blue } Color;
NSNumber *red = @(Red), *green = @(Green), *blue = @(Blue); // => [NSNumber numberWithUnsignedChar:]
```

then the fixed underlying type will be used to select the correct
`NSNumber` creation method.

Boxing a value of enum type will result in a `NSNumber` pointer with a
creation method according to the underlying type of the enum, which can
be a `fixed underlying type`
or a compiler-defined integer type capable of representing the values of
all the members of the enumeration:

```objc
typedef enum : unsigned char { Red, Green, Blue } Color;
Color col = Red;
NSNumber *nsCol = @(col); // => [NSNumber numberWithUnsignedChar:]
```

### Boxed C Strings

A C string literal prefixed by the `'@'` token denotes an `NSString`
literal in the same way a numeric literal prefixed by the `'@'` token
denotes an `NSNumber` literal. When the type of the parenthesized
expression is `(char *)` or `(const char *)`, the result of the
boxed expression is a pointer to an `NSString` object containing
equivalent character data, which is assumed to be '\\0'-terminated and
UTF-8 encoded. The following example converts C-style command line
arguments into `NSString` objects.

```objc
// Partition command line arguments into positional and option arguments.
NSMutableArray *args = [NSMutableArray new];
NSMutableDictionary *options = [NSMutableDictionary new];
while (--argc) {
    const char *arg = *++argv;
    if (strncmp(arg, "--", 2) == 0) {
        options[@(arg + 2)] = @(*++argv);   // --key value
    } else {
        [args addObject:@(arg)];            // positional argument
    }
}
```

As with all C pointers, character pointer expressions can involve
arbitrary pointer arithmetic, therefore programmers must ensure that the
character data is valid. Passing `NULL` as the character pointer will
raise an exception at runtime. When possible, the compiler will reject
`NULL` character pointers used in boxed expressions.

### Boxed C Structures

Boxed expressions support construction of NSValue objects.
It said that C structures can be used, the only requirement is:
structure should be marked with `objc_boxable` attribute.
To support older version of frameworks and/or third-party libraries
you may need to add the attribute via `typedef`.

```objc
struct __attribute__((objc_boxable)) Point {
    // ...
};

typedef struct __attribute__((objc_boxable)) _Size {
    // ...
} Size;

typedef struct _Rect {
    // ...
} Rect;

struct Point p;
NSValue *point = @(p);          // ok
Size s;
NSValue *size = @(s);           // ok

Rect r;
NSValue *bad_rect = @(r);       // error

typedef struct __attribute__((objc_boxable)) _Rect Rect;

NSValue *good_rect = @(r);      // ok
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ObjectiveCLiterals.html. Licence: Apache-2.0 with LLVM exceptions.

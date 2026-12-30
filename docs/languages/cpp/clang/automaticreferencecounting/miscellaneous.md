# AutomaticReferenceCounting: Miscellaneous

### Special methods

#### Memory management methods

A program is ill-formed if it contains a method definition, message send, or
`@selector` expression for any of the following selectors:

- `autorelease`
- `release`
- `retain`
- `retainCount`

#### `dealloc`

A program is ill-formed if it contains a message send or `@selector`
expression for the selector `dealloc`.

A class may provide a method definition for an instance method named
`dealloc`. This method will be called after the final `release` of the
object but before it is deallocated or any of its instance variables are
destroyed. The superclass's implementation of `dealloc` will be called
automatically when the method returns.

The instance variables for an ARC-compiled class will be destroyed at some
point after control enters the `dealloc` method for the root class of the
class. The ordering of the destruction of instance variables is unspecified,
both within a single class and between subclasses and superclasses.

### `@autoreleasepool`

To simplify the use of autorelease pools, and to bring them under the control
of the compiler, a new kind of statement is available in Objective-C. It is
written `@autoreleasepool` followed by a *compound-statement*, i.e. by a new
scope delimited by curly braces. Upon entry to this block, the current state
of the autorelease pool is captured. When the block is exited normally,
whether by fallthrough or directed control flow (such as `return` or
`break`), the autorelease pool is restored to the saved state, releasing all
the objects in it. When the block is exited with an exception, the pool is not
drained.

`@autoreleasepool` may be used in non-ARC translation units, with equivalent
semantics.

A program is ill-formed if it refers to the `NSAutoreleasePool` class.

### Externally-Retained Variables

In some situations, variables with strong ownership are considered
externally-retained by the implementation. This means that the variable is
retained elsewhere, and therefore the implementation can elide retaining and
releasing its value. Such a variable is implicitly `const` for safety. In
contrast with `__unsafe_unretained`, an externally-retained variable still
behaves as a strong variable outside of initialization and destruction. For
instance, when an externally-retained variable is captured in a block the value
of the variable is retained and released on block capture and destruction. It
also affects C++ features such as lambda capture, `decltype`, and template
argument deduction.

Implicitly, the implementation assumes that the `self parameter in a
non-init method` and the `variable in a for-in loop` are externally-retained.

Externally-retained semantics can also be opted into with the
`objc_externally_retained` attribute. This attribute can apply to strong local
variables, functions, methods, or blocks:

```objc
@class WobbleAmount;

@interface Widget : NSObject
-(void)wobble:(WobbleAmount *)amount;
@end

@implementation Widget

-(void)wobble:(WobbleAmount *)amount
         __attribute__((objc_externally_retained)) {
  // 'amount' and 'alias' aren't retained on entry, nor released on exit.
  __attribute__((objc_externally_retained)) WobbleAmount *alias = amount;
}
@end
```

Annotating a function with this attribute makes every parameter with strong
retainable object pointer type externally-retained, unless the variable was
explicitly qualified with `__strong`. For instance, `first_param` is
externally-retained (and therefore `const`) below, but not `second_param`:

```objc
__attribute__((objc_externally_retained))
void f(NSArray *first_param, __strong NSArray *second_param) {
  // ...
}
```

You can test if your compiler has support for `objc_externally_retained` with
`__has_attribute`:

```objc
#if __has_attribute(objc_externally_retained)
// Use externally retained...
#endif
```

### `self`

The `self` parameter variable of a non-init Objective-C method is considered
`externally-retained` by the implementation.
It is undefined behavior, or at least dangerous, to cause an object to be
deallocated during a message send to that object. In an init method, `self`
follows the `init family rules`.

### Fast enumeration iteration variables

If a variable is declared in the condition of an Objective-C fast enumeration
loop, and the variable has no explicit ownership qualifier, then it is
implicitly `externally-retained` so that
objects encountered during the enumeration are not actually retained and
released.

### Blocks

The implicit `const` capture variables created when evaluating a block
literal expression have the same ownership semantics as the local variables
they capture. The capture is performed by reading from the captured variable
and initializing the capture variable with that value; the capture variable is
destroyed when the block literal is, i.e. at the end of the enclosing scope.

The `inference` rules apply equally to
`__block` variables, which is a shift in semantics from non-ARC, where
`__block` variables did not implicitly retain during capture.

`__block` variables of retainable object owner type are moved off the stack
by initializing the heap copy with the result of moving from the stack copy.

With the exception of retains done as part of initializing a `__strong`
parameter variable or reading a `__weak` variable, whenever these semantics
call for retaining a value of block-pointer type, it has the effect of a
`Block_copy`. The optimizer may remove such copies when it sees that the
result is used only as an argument to a call.

When a block pointer type is converted to a non-block pointer type (such as
`id`), `Block_copy` is called. This is necessary because a block allocated
on the stack won't get copied to the heap when the non-block pointer escapes.
A block pointer is implicitly converted to `id` when it is passed to a
function as a variadic argument.

### Exceptions

By default in Objective C, ARC is not exception-safe for normal releases:

- It does not end the lifetime of `__strong` variables when their scopes are
  abnormally terminated by an exception.
- It does not perform releases which would occur at the end of a
  full-expression if that full-expression throws an exception.

A program may be compiled with the option `-fobjc-arc-exceptions` in order to
enable these, or with the option `-fno-objc-arc-exceptions` to explicitly
disable them, with the last such argument "winning".

In Objective-C++, `-fobjc-arc-exceptions` is enabled by default.

ARC does end the lifetimes of `__weak` objects when an exception terminates
their scope unless exceptions are disabled in the compiler.

### Interior pointers

An Objective-C method returning a non-retainable pointer may be annotated with
the `objc_returns_inner_pointer` attribute to indicate that it returns a
handle to the internal data of an object, and that this reference will be
invalidated if the object is destroyed. When such a message is sent to an
object, the object's lifetime will be extended until at least the earliest of:

- the last use of the returned pointer, or any pointer derived from it, in the
  calling function or
- the autorelease pool is restored to a previous state.

As an exception, no extension is required if the receiver is loaded directly
from a `__strong` object with `precise lifetime semantics`.

### C retainable pointer types

A type is a `C retainable pointer type` if it is a pointer to
(possibly qualified) `void` or a pointer to a (possibly qualifier) `struct`
or `class` type.

#### Auditing of C retainable pointer interfaces

`[beginning Apple 4.0, LLVM 3.1]`

A C function may be marked with the `cf_audited_transfer` attribute to
express that, except as otherwise marked with attributes, it obeys the
parameter (consuming vs. non-consuming) and return (retained vs. non-retained)
conventions for a C function of its name, namely:

- A parameter of C retainable pointer type is assumed to not be consumed
  unless it is marked with the `cf_consumed` attribute, and
- A result of C retainable pointer type is assumed to not be returned retained
  unless the function is either marked `cf_returns_retained` or it follows
  the create/copy naming convention and is not marked
  `cf_returns_not_retained`.

A function obeys the `create/copy` naming convention if its name
contains as a substring:

- either "Create" or "Copy" not followed by a lowercase letter, or
- either "create" or "copy" not followed by a lowercase letter and
  not preceded by any letter, whether uppercase or lowercase.

A second attribute, `cf_unknown_transfer`, signifies that a function's
transfer semantics cannot be accurately captured using any of these
annotations. A program is ill-formed if it annotates the same function with
both `cf_audited_transfer` and `cf_unknown_transfer`.

A pragma is provided to facilitate the mass annotation of interfaces:

```objc
#pragma clang arc_cf_code_audited begin
...
#pragma clang arc_cf_code_audited end
```

All C functions declared within the extent of this pragma are treated as if
annotated with the `cf_audited_transfer` attribute unless they otherwise have
the `cf_unknown_transfer` attribute. The pragma is accepted in all language
modes. A program is ill-formed if it attempts to change files, whether by
including a file or ending the current file, within the extent of this pragma.

It is possible to test for all the features in this section with
`__has_feature(arc_cf_code_audited)`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.

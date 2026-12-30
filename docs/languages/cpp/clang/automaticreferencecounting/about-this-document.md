# AutomaticReferenceCounting: About this document

### Purpose

The first and primary purpose of this document is to serve as a complete
technical specification of Automatic Reference Counting. Given a core
Objective-C compiler and runtime, it should be possible to write a compiler and
runtime which implements these new semantics.

The secondary purpose is to act as a rationale for why ARC was designed in this
way. This should remain tightly focused on the technical design and should not
stray into marketing speculation.

### Background

This document assumes a basic familiarity with C.

`Blocks` are a C language extension for creating anonymous functions.
Users interact with and transfer block objects using `block
pointers`, which are represented like a normal pointer. A block may capture
values from local variables; when this occurs, memory must be dynamically
allocated. The initial allocation is done on the stack, but the runtime
provides a `Block_copy` function which, given a block pointer, either copies
the underlying block object to the heap, setting its reference count to 1 and
returning the new block pointer, or (if the block object is already on the
heap) increases its reference count by 1. The paired function is
`Block_release`, which decreases the reference count by 1 and destroys the
object if the count reaches zero and is on the heap.

Objective-C is a set of language extensions, significant enough to be
considered a different language. It is a strict superset of C. The extensions
can also be imposed on C++, producing a language called Objective-C++. The
primary feature is a single-inheritance object system; we briefly describe the
modern dialect.

Objective-C defines a new type kind, collectively called the `object
pointer types`. This kind has two notable builtin members, `id` and
`Class`; `id` is the final supertype of all object pointers. The validity
of conversions between object pointer types is not checked at runtime. Users
may define `classes`; each class is a type, and the pointer to that
type is an object pointer type. A class may have a superclass; its pointer
type is a subtype of its superclass's pointer type. A class has a set of
`ivars`, fields which appear on all instances of that class. For
every class *T* there's an associated metaclass; it has no fields, its
superclass is the metaclass of *T*'s superclass, and its metaclass is a global
class. Every class has a global object whose class is the class's metaclass;
metaclasses have no associated type, so pointers to this object have type
`Class`.

A class declaration (`@interface`) declares a set of `methods`. A
method has a return type, a list of argument types, and a `selector`:
a name like `foo:bar:baz:`, where the number of colons corresponds to the
number of formal arguments. A method may be an instance method, in which case
it can be invoked on objects of the class, or a class method, in which case it
can be invoked on objects of the metaclass. A method may be invoked by
providing an object (called the `receiver`) and a list of formal
arguments interspersed with the selector, like so:

```objc
[receiver foo: fooArg bar: barArg baz: bazArg]
```

This looks in the dynamic class of the receiver for a method with this name,
then in that class's superclass, etc., until it finds something it can execute.
The receiver "expression" may also be the name of a class, in which case the
actual receiver is the class object for that class, or (within method
definitions) it may be `super`, in which case the lookup algorithm starts
with the static superclass instead of the dynamic class. The actual methods
dynamically found in a class are not those declared in the `@interface`, but
those defined in a separate `@implementation` declaration; however, when
compiling a call, typechecking is done based on the methods declared in the
`@interface`.

Method declarations may also be grouped into `protocols`, which are not
inherently associated with any class, but which classes may claim to follow.
Object pointer types may be qualified with additional protocols that the object
is known to support.

`Class extensions` are collections of ivars and methods, designed to
allow a class's `@interface` to be split across multiple files; however,
there is still a primary implementation file which must see the
`@interface`s of all class extensions. `Categories` allow
methods (but not ivars) to be declared *post hoc* on an arbitrary class; the
methods in the category's `@implementation` will be dynamically added to that
class's method tables which the category is loaded at runtime, replacing those
methods in case of a collision.

In the standard environment, objects are allocated on the heap, and their
lifetime is manually managed using a reference count. This is done using two
instance methods which all classes are expected to implement: `retain`
increases the object's reference count by 1, whereas `release` decreases it
by 1 and calls the instance method `dealloc` if the count reaches 0. To
simplify certain operations, there is also an `autorelease pool`, a
thread-local list of objects to call `release` on later; an object can be
added to this pool by calling `autorelease` on it.

Block pointers may be converted to type `id`; block objects are laid out in a
way that makes them compatible with Objective-C objects. There is a builtin
class that all block objects are considered to be objects of; this class
implements `retain` by adjusting the reference count, not by calling
`Block_copy`.

### Evolution

ARC is under continual evolution, and this document must be updated as the
language progresses.

If a change increases the expressiveness of the language, for example by
lifting a restriction or by adding new syntax, the change will be annotated
with a revision marker, like so:

> ARC applies to Objective-C pointer types, block pointer types, and
> `[beginning Apple 8.0, LLVM 3.8]` `BPTRs declared
> within` `extern "BCPL"` blocks.

For now, it is sensible to version this document by the releases of its sole
implementation (and its host project), clang. "LLVM X.Y" refers to an
open-source release of clang from the LLVM project. "Apple X.Y" refers to an
Apple-provided release of the Apple LLVM Compiler. Other organizations that
prepare their own, separately-versioned clang releases and wish to maintain
similar information in this document should send requests to cfe-dev.

If a change decreases the expressiveness of the language, for example by
imposing a new restriction, this should be taken as an oversight in the
original specification and something to be avoided in all versions. Such
changes are generally to be avoided.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.

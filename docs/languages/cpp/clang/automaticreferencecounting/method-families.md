# AutomaticReferenceCounting: Method families

An Objective-C method may fall into a `method family`, which is a
conventional set of behaviors ascribed to it by the Cocoa conventions.

A method is in a certain method family if:

- it has a `objc_method_family` attribute placing it in that family; or if
  not that,
- it does not have an `objc_method_family` attribute placing it in a
  different or no family, and
- its selector falls into the corresponding selector family, and
- its signature obeys the added restrictions of the method family.

A selector is in a certain selector family if, ignoring any leading
underscores, the first component of the selector either consists entirely of
the name of the method family or it begins with that name followed by a
character other than a lowercase letter. For example, `_perform:with:` and
`performWith:` would fall into the `perform` family (if we recognized one),
but `performing:with` would not.

The families and their added restrictions are:

- `alloc` methods must return a retainable object pointer type.

- `copy` methods must return a retainable object pointer type.

- `mutableCopy` methods must return a retainable object pointer type.

- `new` methods must return a retainable object pointer type.

- `init` methods must be instance methods and must return an Objective-C
  pointer type. Additionally, a program is ill-formed if it declares or
  contains a call to an `init` method whose return type is neither `id` nor
  a pointer to a super-class or sub-class of the declaring class (if the method
  was declared on a class) or the static receiver type of the call (if it was
  declared on a protocol).

  There are a fair number of existing methods with `init`-like selectors
  which nonetheless don't follow the `init` conventions. Typically these
  are either accidental naming collisions or helper methods called during
  initialization. Because of the peculiar retain/release behavior of
  `init` methods, it's very important not to treat these methods as
  `init` methods if they aren't meant to be. It was felt that implicitly
  defining these methods out of the family based on the exact relationship
  between the return type and the declaring class would be much too subtle
  and fragile. Therefore we identify a small number of legitimate-seeming
  return types and call everything else an error. This serves the secondary
  purpose of encouraging programmers not to accidentally give methods names
  in the `init` family.

  Note that a method with an `init`-family selector which returns a
  non-Objective-C type (e.g. `void`) is perfectly well-formed; it simply
  isn't in the `init` family.

A program is ill-formed if a method's declarations, implementations, and
overrides do not all have the same method family.

### Explicit method family control

A method may be annotated with the `objc_method_family` attribute to
precisely control which method family it belongs to. If a method in an
`@implementation` does not have this attribute, but there is a method
declared in the corresponding `@interface` that does, then the attribute is
copied to the declaration in the `@implementation`. The attribute is
available outside of ARC, and may be tested for with the preprocessor query
`__has_attribute(objc_method_family)`.

The attribute is spelled
`__attribute__((objc_method_family(` *family* `)))`. If *family* is
`none`, the method has no family, even if it would otherwise be considered to
have one based on its selector and type. Otherwise, *family* must be one of
`alloc`, `copy`, `init`, `mutableCopy`, or `new`, in which case the
method is considered to belong to the corresponding family regardless of its
selector. It is an error if a method that is explicitly added to a family in
this way does not meet the requirements of the family other than the selector
naming convention.

### Semantics of method families

A method's membership in a method family may imply non-standard semantics for
its parameters and return type.

Methods in the `alloc`, `copy`, `mutableCopy`, and `new` families ---
that is, methods in all the currently-defined families except `init` ---
implicitly `return a retained object` as if they were annotated with
the `ns_returns_retained` attribute. This can be overridden by annotating
the method with either of the `ns_returns_autoreleased` or
`ns_returns_not_retained` attributes.

Properties also follow same naming rules as methods. This means that those in
the `alloc`, `copy`, `mutableCopy`, and `new` families provide access
to `retained objects`. This
can be overridden by annotating the property with `ns_returns_not_retained`
attribute.

#### Semantics of `init`

Methods in the `init` family implicitly `consume` their `self` parameter and `return a
retained object`. Neither of
these properties can be altered through attributes.

A call to an `init` method with a receiver that is either `self` (possibly
parenthesized or casted) or `super` is called a `delegate init
call`. It is an error for a delegate init call to be made except from an
`init` method, and excluding blocks within such methods.

As an exception to the `usual rule`, the variable `self`
is mutable in an `init` method and has the usual semantics for a `__strong`
variable. However, it is undefined behavior and the program is ill-formed, no
diagnostic required, if an `init` method attempts to use the previous value
of `self` after the completion of a delegate init call. It is conventional,
but not required, for an `init` method to return `self`.

It is undefined behavior for a program to cause two or more calls to `init`
methods on the same object, except that each `init` method invocation may
perform at most one delegate init call.

#### Related result types

Certain methods are candidates to have `related result types`:

- class methods in the `alloc` and `new` method families
- instance methods in the `init` family
- the instance method `self`
- outside of ARC, the instance methods `retain` and `autorelease`

If the formal result type of such a method is `id` or protocol-qualified
`id`, or a type equal to the declaring class or a superclass, then it is said
to have a related result type. In this case, when invoked in an explicit
message send, it is assumed to return a type related to the type of the
receiver:

- if it is a class method, and the receiver is a class name `T`, the message
  send expression has type `T*`; otherwise
- if it is an instance method, and the receiver has type `T`, the message
  send expression has type `T`; otherwise
- the message send expression has the normal result type of the method.

This is a new rule of the Objective-C language and applies outside of ARC.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.

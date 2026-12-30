# AutomaticReferenceCounting: Retainable object pointers

This section describes retainable object pointers, their basic operations, and
the restrictions imposed on their use under ARC. Note in particular that it
covers the rules for pointer *values* (patterns of bits indicating the location
of a pointed-to object), not pointer *objects* (locations in memory which store
pointer values). The rules for objects are covered in the next section.

A `retainable object pointer` (or "retainable pointer") is a value of
a `retainable object pointer type` ("retainable type"). There are
three kinds of retainable object pointer types:

- block pointers (formed by applying the caret (`^`) declarator sigil to a
  function type)
- Objective-C object pointers (`id`, `Class`, `NSFoo*`, etc.)
- typedefs marked with `__attribute__((NSObject))`

Other pointer types, such as `int*` and `CFStringRef`, are not subject to
ARC's semantics and restrictions.

The use of `__attribute__((NSObject))` typedefs is not recommended. If it's
absolutely necessary to use this attribute, be very explicit about using the
typedef, and do not assume that it will be preserved by language features like
`__typeof` and C++ template argument substitution.

### Retain count semantics

A retainable object pointer is either a `null pointer` or a pointer
to a valid object. Furthermore, if it has block pointer type and is not
`null` then it must actually be a pointer to a block object, and if it has
`Class` type (possibly protocol-qualified) then it must actually be a pointer
to a class object. Otherwise ARC does not enforce the Objective-C type system
as long as the implementing methods follow the signature of the static type.
It is undefined behavior if ARC is exposed to an invalid pointer.

For ARC's purposes, a valid object is one with "well-behaved" retaining
operations. Specifically, the object must be laid out such that the
Objective-C message send machinery can successfully send it the following
messages:

- `retain`, taking no arguments and returning a pointer to the object.
- `release`, taking no arguments and returning `void`.
- `autorelease`, taking no arguments and returning a pointer to the object.

The behavior of these methods is constrained in the following ways. The term
`high-level semantics` is an intentionally vague term; the intent is
that programmers must implement these methods in a way such that the compiler,
modifying code in ways it deems safe according to these constraints, will not
violate their requirements. For example, if the user puts logging statements
in `retain`, they should not be surprised if those statements are executed
more or less often depending on optimization settings. These constraints are
not exhaustive of the optimization opportunities: values held in local
variables are subject to additional restrictions, described later in this
document.

It is undefined behavior if a computation history featuring a send of
`retain` followed by a send of `release` to the same object, with no
intervening `release` on that object, is not equivalent under the high-level
semantics to a computation history in which these sends are removed. Note that
this implies that these methods may not raise exceptions.

It is undefined behavior if a computation history features any use whatsoever
of an object following the completion of a send of `release` that is not
preceded by a send of `retain` to the same object.

The behavior of `autorelease` must be equivalent to sending `release` when
one of the autorelease pools currently in scope is popped. It may not throw an
exception.

When the semantics call for performing one of these operations on a retainable
object pointer, if that pointer is `null` then the effect is a no-op.

All of the semantics described in this document are subject to additional
`optimization rules` which permit the removal or
optimization of operations based on local knowledge of data flow. The
semantics describe the high-level behaviors that the compiler implements, not
an exact sequence of operations that a program will be compiled into.

### Retainable object pointers as operands and arguments

In general, ARC does not perform retain or release operations when simply using
a retainable object pointer as an operand within an expression. This includes:

- loading a retainable pointer from an object with non-weak `ownership`,
- passing a retainable pointer as an argument to a function or method, and
- receiving a retainable pointer as the result of a function or method call.

The remainder of this section describes exceptions to these rules, how those
exceptions are detected, and what those exceptions imply semantically.

#### Consumed parameters

A function or method parameter of retainable object pointer type may be marked
as `consumed`, signifying that the callee expects to take ownership
of a +1 retain count. This is done by adding the `ns_consumed` attribute to
the parameter declaration, like so:

```objc
void foo(__attribute((ns_consumed)) id x);
- (void) foo: (id) __attribute((ns_consumed)) x;
```

This attribute is part of the type of the function or method, not the type of
the parameter. It controls only how the argument is passed and received.

When passing such an argument, ARC retains the argument prior to making the
call.

When receiving such an argument, ARC releases the argument at the end of the
function, subject to the usual optimizations for local values.

The implicit `self` parameter of a method may be marked as consumed by adding
`__attribute__((ns_consumes_self))` to the method declaration. Methods in
the `init` `family` are treated as if they were
implicitly marked with this attribute.

It is undefined behavior if an Objective-C message send to a method with
`ns_consumed` parameters (other than self) is made with a null receiver. It
is undefined behavior if the method to which an Objective-C message send
statically resolves to has a different set of `ns_consumed` parameters than
the method it dynamically resolves to. It is undefined behavior if a block or
function call is made through a static type with a different set of
`ns_consumed` parameters than the implementation of the called block or
function.

#### Retained return values

A function or method which returns a retainable object pointer type may be
marked as returning a retained value, signifying that the caller expects to take
ownership of a +1 retain count. This is done by adding the
`ns_returns_retained` attribute to the function or method declaration, like
so:

```objc
id foo(void) __attribute((ns_returns_retained));
- (id) foo __attribute((ns_returns_retained));
```

This attribute is part of the type of the function or method.

When returning from such a function or method, ARC retains the value at the
point of evaluation of the return statement, before leaving all local scopes.

When receiving a return result from such a function or method, ARC releases the
value at the end of the full-expression it is contained within, subject to the
usual optimizations for local values.

Methods in the `alloc`, `copy`, `init`, `mutableCopy`, and `new`
`families` are implicitly marked
`__attribute__((ns_returns_retained))`. This may be suppressed by explicitly
marking the method `__attribute__((ns_returns_not_retained))`.

It is undefined behavior if the method to which an Objective-C message send
statically resolves has different retain semantics on its result from the
method it dynamically resolves to. It is undefined behavior if a block or
function call is made through a static type with different retain semantics on
its result from the implementation of the called block or function.

#### Unretained return values

A method or function which returns a retainable object type but does not return
a retained value must ensure that the object is still valid across the return
boundary.

When returning from such a function or method, ARC retains the value at the
point of evaluation of the return statement, then leaves all local scopes, and
then balances out the retain while ensuring that the value lives across the
call boundary. In the worst case, this may involve an `autorelease`, but
callers must not assume that the value is actually in the autorelease pool.

ARC performs no extra mandatory work on the caller side, although it may elect
to do something to shorten the lifetime of the returned value.

A method or function may be marked with
`__attribute__((ns_returns_autoreleased))` to indicate that it returns a
pointer which is guaranteed to be valid at least as long as the innermost
autorelease pool. There are no additional semantics enforced in the definition
of such a method; it merely enables optimizations in callers.

#### Bridged casts

A `bridged cast` is a C-style cast annotated with one of three
keywords:

- `(__bridge T) op` casts the operand to the destination type `T`. If
  `T` is a retainable object pointer type, then `op` must have a
  non-retainable pointer type. If `T` is a non-retainable pointer type,
  then `op` must have a retainable object pointer type. Otherwise the cast
  is ill-formed. There is no transfer of ownership, and ARC inserts no retain
  operations.
- `(__bridge_retained T) op` casts the operand, which must have retainable
  object pointer type, to the destination type, which must be a non-retainable
  pointer type. ARC retains the value, subject to the usual optimizations on
  local values, and the recipient is responsible for balancing that +1.
- `(__bridge_transfer T) op` casts the operand, which must have
  non-retainable pointer type, to the destination type, which must be a
  retainable object pointer type. ARC will release the value at the end of
  the enclosing full-expression, subject to the usual optimizations on local
  values.

These casts are required in order to transfer objects in and out of ARC
control; see the rationale in the section on `conversion of retainable
object pointers`.

Using a `__bridge_retained` or `__bridge_transfer` cast purely to convince
ARC to emit an unbalanced retain or release, respectively, is poor form.

### Restrictions

#### Conversion of retainable object pointers

In general, a program which attempts to implicitly or explicitly convert a
value of retainable object pointer type to any non-retainable type, or
vice-versa, is ill-formed. For example, an Objective-C object pointer shall
not be converted to `void*`. As an exception, cast to `intptr_t` is
allowed because such casts are not transferring ownership. The `bridged
casts` may be used to perform these conversions
where necessary.

However, the following exceptions apply.

#### Conversion to retainable object pointer type of expressions with known semantics

`[beginning Apple 4.0, LLVM 3.1]`
`These exceptions have been greatly expanded; they previously applied
only to a much-reduced subset which is difficult to categorize but which
included null pointers, message sends (under the given rules), and the various
global constants.`

An unbridged conversion to a retainable object pointer type from a type other
than a retainable object pointer type is ill-formed, as discussed above, unless
the operand of the cast has a syntactic form which is known retained, known
unretained, or known retain-agnostic.

An expression is `known retain-agnostic` if it is:

- an Objective-C string literal,
- a load from a `const` system global variable of `C retainable pointer
  type`, or
- a null pointer constant.

An expression is `known unretained` if it is an rvalue of `C
retainable pointer type` and it is:

- a direct call to a function, and either that function has the
  `cf_returns_not_retained` attribute or it is an `audited` function that does not have the
  `cf_returns_retained` attribute and does not follow the create/copy naming
  convention,
- a message send, and the declared method either has the
  `cf_returns_not_retained` attribute or it has neither the
  `cf_returns_retained` attribute nor a `selector family` that implies a retained result, or
- `[beginning LLVM 3.6]` `a load from a` `const`
  `non-system global variable.`

An expression is `known retained` if it is an rvalue of `C
retainable pointer type` and it is:

- a message send, and the declared method either has the
  `cf_returns_retained` attribute, or it does not have the
  `cf_returns_not_retained` attribute but it does have a `selector
  family` that implies a retained result.

Furthermore:

- a comma expression is classified according to its right-hand side,
- a statement expression is classified according to its result expression, if
  it has one,
- an lvalue-to-rvalue conversion applied to an Objective-C property lvalue is
  classified according to the underlying message send, and
- a conditional operator is classified according to its second and third
  operands, if they agree in classification, or else the other if one is known
  retain-agnostic.

If the cast operand is known retained, the conversion is treated as a
`__bridge_transfer` cast. If the cast operand is known unretained or known
retain-agnostic, the conversion is treated as a `__bridge` cast.

#### Conversion from retainable object pointer type in certain contexts

`[beginning Apple 4.0, LLVM 3.1]`

If an expression of retainable object pointer type is explicitly cast to a
`C retainable pointer type`, the program is
ill-formed as discussed above unless the result is immediately used:

- to initialize a parameter in an Objective-C message send where the parameter
  is not marked with the `cf_consumed` attribute, or
- to initialize a parameter in a direct call to an
  `audited` function where the parameter is
  not marked with the `cf_consumed` attribute.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.

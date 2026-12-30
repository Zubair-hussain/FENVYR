# AutomaticReferenceCounting: Ownership qualification

This section describes the behavior of *objects* of retainable object pointer
type; that is, locations in memory which store retainable object pointers.

A type is a `retainable object owner type` if it is a retainable
object pointer type or an array type whose element type is a retainable object
owner type.

An `ownership qualifier` is a type qualifier which applies only to
retainable object owner types. An array type is ownership-qualified according
to its element type, and adding an ownership qualifier to an array type so
qualifies its element type.

A program is ill-formed if it attempts to apply an ownership qualifier to a
type which is already ownership-qualified, even if it is the same qualifier.
There is a single exception to this rule: an ownership qualifier may be applied
to a substituted template type parameter, which overrides the ownership
qualifier provided by the template argument.

When forming a function type, the result type is adjusted so that any
top-level ownership qualifier is deleted.

Except as described under the `inference rules`,
a program is ill-formed if it attempts to form a pointer or reference type to a
retainable object owner type which lacks an ownership qualifier.

There are four ownership qualifiers:

- `__autoreleasing`
- `__strong`
- `__unsafe_unretained`
- `__weak`

A type is `nontrivially ownership-qualified` if it is qualified with
`__autoreleasing`, `__strong`, or `__weak`.

### Spelling

The names of the ownership qualifiers are reserved for the implementation. A
program may not assume that they are or are not implemented with macros, or
what those macros expand to.

An ownership qualifier may be written anywhere that any other type qualifier
may be written.

If an ownership qualifier appears in the *declaration-specifiers*, the
following rules apply:

- if the type specifier is a retainable object owner type, the qualifier
  initially applies to that type;
- otherwise, if the outermost non-array declarator is a pointer
  or block pointer declarator, the qualifier initially applies to
  that type;
- otherwise the program is ill-formed.
- If the qualifier is so applied at a position in the declaration
  where the next-innermost declarator is a function declarator, and
  there is a block declarator within that function declarator, then
  the qualifier applies instead to that block declarator and this rule
  is considered afresh beginning from the new position.

If an ownership qualifier appears on the declarator name, or on the declared
object, it is applied to the innermost pointer or block-pointer type.

If an ownership qualifier appears anywhere else in a declarator, it applies to
the type there.

#### Property declarations

A property of retainable object pointer type may have ownership. If the
property's type is ownership-qualified, then the property has that ownership.
If the property has one of the following modifiers, then the property has the
corresponding ownership. A property is ill-formed if it has conflicting
sources of ownership, or if it has redundant ownership modifiers, or if it has
`__autoreleasing` ownership.

- `assign` implies `__unsafe_unretained` ownership.
- `copy` implies `__strong` ownership, as well as the usual behavior of
  copy semantics on the setter.
- `retain` implies `__strong` ownership.
- `strong` implies `__strong` ownership.
- `unsafe_unretained` implies `__unsafe_unretained` ownership.
- `weak` implies `__weak` ownership.

With the exception of `weak`, these modifiers are available in non-ARC
modes.

A property's specified ownership is preserved in its metadata, but otherwise
the meaning is purely conventional unless the property is synthesized. If a
property is synthesized, then the `associated instance variable` is
the instance variable which is named, possibly implicitly, by the
`@synthesize` declaration. If the associated instance variable already
exists, then its ownership qualification must equal the ownership of the
property; otherwise, the instance variable is created with that ownership
qualification.

A property of retainable object pointer type which is synthesized without a
source of ownership has the ownership of its associated instance variable, if it
already exists; otherwise, `[beginning Apple 3.1, LLVM 3.1]`
`its ownership is implicitly` `strong`. Prior to this revision, it
was ill-formed to synthesize such a property.

Applying `__attribute__((NSObject))` to a property not of retainable object
pointer type has the same behavior it does outside of ARC: it requires the
property type to be some sort of pointer and permits the use of modifiers other
than `assign`. These modifiers only affect the synthesized getter and
setter; direct accesses to the ivar (even if synthesized) still have primitive
semantics, and the value in the ivar will not be automatically released during
deallocation.

### Semantics

There are five `managed operations` which may be performed on an
object of retainable object pointer type. Each qualifier specifies different
semantics for each of these operations. It is still undefined behavior to
access an object outside of its lifetime.

A load or store with "primitive semantics" has the same semantics as the
respective operation would have on an `void*` lvalue with the same alignment
and non-ownership qualification.

`Reading` occurs when performing a lvalue-to-rvalue conversion on an
object lvalue.

- For `__weak` objects, the current pointee is retained and then released at
  the end of the current full-expression. In particular, messaging a `__weak`
  object keeps the object retained until the end of the full expression.

  ```objc
  __weak MyObject *weakObj;

  void foo() {
    // weakObj is retained before the message send and released at the end of
    // the full expression.
    [weakObj m];
  }
  ```

  This must execute atomically with respect to assignments and to the final
  release of the pointee.

- For all other objects, the lvalue is loaded with primitive semantics.

`Assignment` occurs when evaluating an assignment operator. The
semantics vary based on the qualification:

- For `__strong` objects, the new pointee is first retained; second, the
  lvalue is loaded with primitive semantics; third, the new pointee is stored
  into the lvalue with primitive semantics; and finally, the old pointee is
  released. This is not performed atomically; external synchronization must be
  used to make this safe in the face of concurrent loads and stores.
- For `__weak` objects, the lvalue is updated to point to the new pointee,
  unless the new pointee is an object currently undergoing deallocation, in
  which case the lvalue is updated to a null pointer. This must execute
  atomically with respect to other assignments to the object, to reads from the
  object, and to the final release of the new pointee.
- For `__unsafe_unretained` objects, the new pointee is stored into the
  lvalue using primitive semantics.
- For `__autoreleasing` objects, the new pointee is retained, autoreleased,
  and stored into the lvalue using primitive semantics.

`Initialization` occurs when an object's lifetime begins, which
depends on its storage duration. Initialization proceeds in two stages:

1. First, a null pointer is stored into the lvalue using primitive semantics.
   This step is skipped if the object is `__unsafe_unretained`.
2. Second, if the object has an initializer, that expression is evaluated and
   then assigned into the object using the usual assignment semantics.

`Destruction` occurs when an object's lifetime ends. In all cases it
is semantically equivalent to assigning a null pointer to the object, with the
proviso that of course the object cannot be legally read after the object's
lifetime ends.

`Moving` occurs in specific situations where an lvalue is "moved
from", meaning that its current pointee will be used but the object may be left
in a different (but still valid) state. This arises with `__block` variables
and rvalue references in C++. For `__strong` lvalues, moving is equivalent
to loading the lvalue with primitive semantics, writing a null pointer to it
with primitive semantics, and then releasing the result of the load at the end
of the current full-expression. For all other lvalues, moving is equivalent to
reading the object.

### Restrictions

#### Weak-unavailable types

It is explicitly permitted for Objective-C classes to not support `__weak`
references. It is undefined behavior to perform an operation with weak
assignment semantics with a pointer to an Objective-C object whose class does
not support `__weak` references.

A class may indicate that it does not support weak references by providing the
`objc_arc_weak_reference_unavailable` attribute on the class's interface declaration. A
retainable object pointer type is **weak-unavailable** if it
is a pointer to an (optionally protocol-qualified) Objective-C class `T` where
`T` or one of its superclasses has the `objc_arc_weak_reference_unavailable`
attribute. A program is ill-formed if it applies the `__weak` ownership
qualifier to a weak-unavailable type or if the value operand of a weak
assignment operation has a weak-unavailable type.

#### Storage duration of `__autoreleasing` objects

A program is ill-formed if it declares an `__autoreleasing` object of
non-automatic storage duration. A program is ill-formed if it captures an
`__autoreleasing` object in a block or, unless by reference, in a C++11
lambda.

It is undefined behavior if a non-null pointer is assigned to an
`__autoreleasing` object while an autorelease pool is in scope and then that
object is read after the autorelease pool's scope is left.

#### Conversion of pointers to ownership-qualified types

A program is ill-formed if an expression of type `T*` is converted,
explicitly or implicitly, to the type `U*`, where `T` and `U` have
different ownership qualification, unless:

- `T` is qualified with `__strong`, `__autoreleasing`, or
  `__unsafe_unretained`, and `U` is qualified with both `const` and
  `__unsafe_unretained`; or
- either `T` or `U` is `cv void`, where `cv` is an optional sequence
  of non-ownership qualifiers; or
- the conversion is requested with a `reinterpret_cast` in Objective-C++; or
- the conversion is a well-formed `pass-by-writeback`.

The analogous rule applies to `T&` and `U&` in Objective-C++.

It is undefined behavior to access an ownership-qualified object through an
lvalue of a differently-qualified type, except that any non-`__weak` object
may be read through an `__unsafe_unretained` lvalue.

It is undefined behavior if the storage of a `__strong` or `__weak`
object is not properly initialized before the first managed operation
is performed on the object, or if the storage of such an object is freed
or reused before the object has been properly deinitialized. Storage for
a `__strong` or `__weak` object may be properly initialized by filling
it with the representation of a null pointer, e.g. by acquiring the memory
with `calloc` or using `bzero` to zero it out. A `__strong` or
`__weak` object may be properly deinitialized by assigning a null pointer
into it. A `__strong` object may also be properly initialized
by copying into it (e.g. with `memcpy`) the representation of a
different `__strong` object whose storage has been properly initialized;
doing this properly deinitializes the source object and causes its storage
to no longer be properly initialized. A `__weak` object may not be
representation-copied in this way.

These requirements are followed automatically for objects whose
initialization and deinitialization are under the control of ARC:

- objects of static, automatic, and temporary storage duration
- instance variables of Objective-C objects
- elements of arrays where the array object's initialization and
  deinitialization are under the control of ARC
- fields of Objective-C struct types where the struct object's
  initialization and deinitialization are under the control of ARC
- non-static data members of Objective-C++ non-union class types
- Objective-C++ objects and arrays of dynamic storage duration created
  with the `new` or `new[]` operators and destroyed with the
  corresponding `delete` or `delete[]` operator

They are not followed automatically for these objects:

- objects of dynamic storage duration created in other memory, such as
  that returned by `malloc`
- union members

Note that dynamically-allocated Objective-C++ arrays of
nontrivially-ownership-qualified type are not ABI-compatible with non-ARC
code because the non-ARC code will consider the element type to be POD.
Such arrays that are `new[]`'d in ARC translation units cannot be
`delete[]`'d in non-ARC translation units and vice-versa.

#### Passing to an out parameter by writeback

If the argument passed to a parameter of type `T __autoreleasing *` has type
`U oq *`, where `oq` is an ownership qualifier, then the argument is a
candidate for `pass-by-writeback`` if:

- `oq` is `__strong` or `__weak`, and
- it would be legal to initialize a `T __strong *` with a `U __strong *`.

For purposes of overload resolution, an implicit conversion sequence requiring
a pass-by-writeback is always worse than an implicit conversion sequence not
requiring a pass-by-writeback.

The pass-by-writeback is ill-formed if the argument expression does not have a
legal form:

- `&var`, where `var` is a scalar variable of automatic storage duration
  with retainable object pointer type
- a conditional expression where the second and third operands are both legal
  forms
- a cast whose operand is a legal form
- a null pointer constant

A pass-by-writeback is evaluated as follows:

1. The argument is evaluated to yield a pointer `p` of type `U oq *`.
2. If `p` is a null pointer, then a null pointer is passed as the argument,
   and no further work is required for the pass-by-writeback.
3. Otherwise, a temporary of type `T __autoreleasing` is created and
   initialized to a null pointer.
4. If the parameter is not an Objective-C method parameter marked `out`,
   then `*p` is read, and the result is written into the temporary with
   primitive semantics.
5. The address of the temporary is passed as the argument to the actual call.
6. After the call completes, the temporary is loaded with primitive
   semantics, and that value is assigned into `*p`.

#### Ownership-qualified fields of structs and unions

A member of a struct or union may be declared to have ownership-qualified
type. If the type is qualified with `__unsafe_unretained`, the semantics
of the containing aggregate are unchanged from the semantics of an unqualified type in a non-ARC mode. If the type is qualified with `__autoreleasing`, the program is ill-formed. Otherwise, if the type is nontrivially ownership-qualified, additional rules apply.

Both Objective-C and Objective-C++ support nontrivially ownership-qualified
fields. Due to formal differences between the standards, the formal
treatment is different; however, the basic language model is intended to
be the same for identical code.

In Objective-C++, nontrivially ownership-qualified types are treated
for nearly all purposes as if they were class types with non-trivial
default constructors, copy constructors, move constructors, copy assignment
operators, move assignment operators, and destructors. This includes the
determination of the triviality of special members of classes with a
non-static data member of such a type.

In Objective-C, the definition cannot be so succinct: because the C
standard lacks rules for non-trivial types, those rules must first be
developed. They are given in the next section. The intent is that these
rules are largely consistent with the rules of C++ for code expressible
in both languages.

##### Formal rules for non-trivial types in C

The following are base rules which can be added to C to support
implementation-defined non-trivial types.

A type in C is said to be *non-trivial to copy*, *non-trivial to destroy*,
or *non-trivial to default-initialize* if:

- it is a struct or union containing a member whose type is non-trivial
  to (respectively) copy, destroy, or default-initialize;
- it is a qualified type whose unqualified type is non-trivial to
  (respectively) copy, destroy, or default-initialize (for at least
  the standard C qualifiers); or
- it is an array type whose element type is non-trivial to (respectively)
  copy, destroy, or default-initialize.

A type in C is said to be *illegal to copy*, *illegal to destroy*, or
*illegal to default-initialize* if:

- it is a union which contains a member whose type is either illegal
  or non-trivial to (respectively) copy, destroy, or initialize;
- it is a qualified type whose unqualified type is illegal to
  (respectively) copy, destroy, or default-initialize (for at least
  the standard C qualifiers); or
- it is an array type whose element type is illegal to (respectively)
  copy, destroy, or default-initialize.

No type describable under the rules of the C standard shall be either
non-trivial or illegal to copy, destroy, or default-initialize.
An implementation may provide additional types which have one or more
of these properties.

An expression calls for a type to be copied if it:

- passes an argument of that type to a function call,
- defines a function which declares a parameter of that type,
- calls or defines a function which returns a value of that type,
- assigns to an l-value of that type, or
- converts an l-value of that type to an r-value.

A program calls for a type to be destroyed if it:

- passes an argument of that type to a function call,
- defines a function which declares a parameter of that type,
- calls or defines a function which returns a value of that type,
- creates an object of automatic storage duration of that type,
- assigns to an l-value of that type, or
- converts an l-value of that type to an r-value.

A program calls for a type to be default-initialized if it:

- declares a variable of that type without an initializer.

An expression is ill-formed if calls for a type to be copied,
destroyed, or default-initialized and that type is illegal to
(respectively) copy, destroy, or default-initialize.

A program is ill-formed if it contains a function type specifier
with a parameter or return type that is illegal to copy or
destroy. If a function type specifier would be ill-formed for this
reason except that the parameter or return type was incomplete at
that point in the translation unit, the program is ill-formed but
no diagnostic is required.

A `goto` or `switch` is ill-formed if it jumps into the scope of
an object of automatic storage duration whose type is non-trivial to
destroy.

C specifies that it is generally undefined behavior to access an l-value
if there is no object of that type at that location. Implementations
are often lenient about this, but non-trivial types generally require
it to be enforced more strictly. The following rules apply:

The *static subobjects* of a type `T` at a location `L` are:

- an object of type `T` spanning from `L` to `L + sizeof(T)`;
- if `T` is a struct type, then for each field `f` of that struct,
  the static subobjects of `T` at location `L + offsetof(T, .f)`; and
- if `T` is the array type `E[N]`, then for each `i` satisfying
  `0 <= i < N`, the static subobjects of `E` at location
  `L + i * sizeof(E)`.

If an l-value is converted to an r-value, then all static subobjects
whose types are non-trivial to copy are accessed. If an l-value is
assigned to, or if an object of automatic storage duration goes out of
scope, then all static subobjects of types that are non-trivial to destroy
are accessed.

A dynamic object is created at a location if an initialization initializes
an object of that type there. A dynamic object ceases to exist at a
location if the memory is repurposed. Memory is repurposed if it is
freed or if a different dynamic object is created there, for example by
assigning into a different union member. An implementation may provide
additional rules for what constitutes creating or destroying a dynamic
object.

If an object is accessed under these rules at a location where no such
dynamic object exists, the program has undefined behavior.
If memory for a location is repurposed while a dynamic object that is
non-trivial to destroy exists at that location, the program has
undefined behavior.

##### Application of the formal C rules to nontrivial ownership qualifiers

Nontrivially ownership-qualified types are considered non-trivial
to copy, destroy, and default-initialize.

A dynamic object of nontrivially ownership-qualified type contingently
exists at a location if the memory is filled with a zero pattern, e.g.
by `calloc` or `bzero`. Such an object can be safely accessed in
all of the cases above, but its memory can also be safely repurposed.
Assigning a null pointer into an l-value of `__weak` or
`__strong`-qualified type accesses the dynamic object there (and thus
may have undefined behavior if no such object exists), but afterwards
the object's memory is guaranteed to be filled with a zero pattern
and thus may be either further accessed or repurposed as needed.
The upshot is that programs may safely initialize dynamically-allocated
memory for nontrivially ownership-qualified types by ensuring it is zero-initialized, and they may safely deinitialize memory before
freeing it by storing `nil` into any `__strong` or `__weak`
references previously created in that memory.

##### C/C++ compatibility for structs and unions with non-trivial members

Structs and unions with non-trivial members are compatible in
different language modes (e.g. between Objective-C and Objective-C++,
or between ARC and non-ARC modes) under the following conditions:

- The types must be compatible ignoring ownership qualifiers according
  to the baseline, non-ARC rules (e.g. C struct compatibility or C++'s
  ODR). This condition implies a pairwise correspondence between
  fields.

  Note that an Objective-C++ class with base classes, a user-provided
  copy or move constructor, or a user-provided destructor is never
  compatible with an Objective-C type.

- If two fields correspond as above, and at least one of the fields is
  ownership-qualified, then:

  - the fields must be identically qualified, or else
  - one type must be unqualified (and thus declared in a non-ARC mode),
    and the other type must be qualified with `__unsafe_unretained`
    or `__strong`.

  Note that `__weak` fields must always be declared `__weak` because
  of the need to pin those fields in memory and keep them properly
  registered with the Objective-C runtime. Non-ARC modes may still
  declare fields `__weak` by enabling `-fobjc-weak`.

These compatibility rules permit a function that takes a parameter
of non-trivial struct type to be written in ARC and called from
non-ARC or vice-versa. The convention for this always transfers
ownership of objects stored in `__strong` fields from the caller
to the callee, just as for an `ns_consumed` argument. Therefore,
non-ARC callers must ensure that such fields are initialized to a +1
reference, and non-ARC callees must balance that +1 by releasing the
reference or transferring it as appropriate.

Likewise, a function returning a non-trivial struct may be written in
ARC and called from non-ARC or vice-versa. The convention for this
always transfers ownership of objects stored in `__strong` fields
from the callee to the caller, and so callees must initialize such
fields with +1 references, and callers must balance that +1 by releasing
or transferring them.

Similar transfers of responsibility occur for `__weak` fields, but
since both sides must use native `__weak` support to ensure
calling convention compatibility, this transfer is always handled
automatically by the compiler.

### Ownership inference

#### Objects

If an object is declared with retainable object owner type, but without an
explicit ownership qualifier, its type is implicitly adjusted to have
`__strong` qualification.

As a special case, if the object's base type is `Class` (possibly
protocol-qualified), the type is adjusted to have `__unsafe_unretained`
qualification instead.

#### Indirect parameters

If a function or method parameter has type `T*`, where `T` is an
ownership-unqualified retainable object pointer type, then:

- if `T` is `const`-qualified or `Class`, then it is implicitly
  qualified with `__unsafe_unretained`;
- otherwise, it is implicitly qualified with `__autoreleasing`.

Such a type written anywhere else would be ill-formed by the general rule
requiring ownership qualifiers.

This rule does not apply in Objective-C++ if a parameter's type is dependent in
a template pattern and is only *instantiated* to a type which would be a
pointer to an unqualified retainable object pointer type. Such code is still
ill-formed.

#### Template arguments

If a template argument for a template type parameter is a retainable object
owner type that does not have an explicit ownership qualifier, it is adjusted
to have `__strong` qualification. This adjustment occurs regardless of
whether the template argument was deduced or explicitly specified.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.

# Pointer Authentication: Language features

There are three levels of the pointer authentication language feature:

- The language implementation automatically signs and authenticates function
  pointers (and certain data pointers) across a variety of standard situations,
  including return addresses, function pointers, and C++ virtual functions. The
  intent is for all pointers to code in program memory to be signed in some way
  and for all branches to code in program text to authenticate those
  signatures. In addition to the code pointers themselves, we also use pointer
  authentication to protect data values that directly or indirectly influence
  control flow or program integrity, or can provide attackers with some other
  powerful program compromise.
- The language also provides extensions to override the default rules used by
  the language implementation. For example, the `__ptrauth` type qualifier
  can be used to change how pointers or pointer sized integers are signed when
  they are stored in a particular variable or field; this provides much stronger
  protection than is guaranteed by the default rules for C function and data
  pointers.
- Finally, the language provides the `<ptrauth.h>` intrinsic interface for
  manually signing and authenticating pointers in code. These can be used in
  circumstances where very specific behavior is required.

### Language implementation

For the most part, pointer authentication is an unobserved detail of the
implementation of the programming language. Any element of the language
implementation that would perform an indirect branch to a pointer is implicitly
altered so that the pointer is signed when first constructed and authenticated
when the branch is performed. This includes:

- indirect-call features in the programming language, such as C function
  pointers, C++ virtual functions, C++ member function pointers, the "blocks"
  C extension, and so on;
- returning from a function, no matter how it is called; and
- indirect calls introduced by the implementation, such as branches through the
  global offset table (GOT) used to implement direct calls to functions defined
  outside of the current shared object.

For more information about this, see the [Language ABI](#language-abi) section.

However, some aspects of the implementation are observable by the programmer or
otherwise require special notice.

#### C data pointers

The current implementation in Clang does not sign pointers to ordinary data by
default. For a partial explanation of the reasoning behind this, see the
[Theory of operation](#theory-of-operation) section.

A specific data pointer which is more security-sensitive than most can be
signed using the [`__ptrauth` qualifier](#ptrauth-qualifier) or using the `<ptrauth.h>`
intrinsics.

#### C function pointers

The C standard imposes restrictions on the representation and semantics of
function pointer types which make it difficult to achieve satisfactory
signature diversity in the default language rules. See [Attacks on pointer
authentication](#attacks-on-pointer-authentication) for more information about signature diversity. Programmers
should strongly consider using the `__ptrauth` qualifier to improve the
protections for important function pointers, such as the components of of
a hand-rolled "v-table"; see the section on the [`__ptrauth` qualifier](#ptrauth-qualifier) for
details.

The value of a pointer to a C function includes a signature, even when the
value is cast to a non-function-pointer type like `void*` or `intptr_t`. On
implementations that use high bits to store the signature, this means that
relational comparisons and hashes will vary according to the exact signature
value, which is likely to change between executions of a program. In some
implementations, it may also vary based on the exact function pointer type.

#### Null pointers

In principle, an implementation could derive the signed null pointer value
simply by applying the standard signing algorithm to the raw null pointer
value. However, for likely signing algorithms, this would mean that the signed
null pointer value would no longer be statically known, which would have many
negative consequences. For one, it would become substantially more expensive
to emit null pointer values or to perform null-pointer checks. For another,
the pervasive (even if technically unportable) assumption that null pointers
are bitwise zero would be invalidated, making it substantially more difficult
to adopt pointer authentication, as well as weakening common optimizations for
zero-initialized memory such as the use of `.bzz` sections. Therefore it is
beneficial to treat null pointers specially by giving them their usual
representation. On AArch64, this requires additional code when working with
possibly-null pointers, such as when copying a pointer field that has been
signed with address diversity.

While this representation of nulls is the safest option for the general case,
there are some situations in which a null pointer may have important semantic
or security impact. For that purpose Clang has the concept of a pointer
authentication schema that signs and authenticates null values.

#### Return addresses

The current implementation in Clang implicitly signs the return addresses in
function calls. While the value of the return address is technically an
implementation detail of a function, there are some important libraries and
development tools which rely on manually walking the chain of stack frames.
These tools must be updated to correctly account for pointer authentication,
either by stripping signatures (if security is not important for the tool, e.g.
if it is capturing a stack trace during a crash) or properly authenticating
them. More information about how these values are signed is available in the
[Language ABI](#language-abi) section.

#### C++ virtual functions

The current implementation in Clang signs virtual function pointers with
a discriminator derived from the full signature of the overridden method,
including the method name and parameter types. It is possible to write C++
code that relies on v-table layout remaining constant despite changes to
a method signature; for example, a parameter might be a `typedef` that
resolves to a different type based on a build setting. Such code violates
C++'s One Definition Rule (ODR), but that violation is not normally detected;
however, pointer authentication will detect it.

### Language extensions

#### Feature testing

Whether the current target uses pointer authentication can be tested for with
a number of different tests.

- `__PTRAUTH__` macro is defined if `<ptrauth.h>` provides its normal
  interface. This implies support for the pointer authentication intrinsics
  and the `__ptrauth` qualifier.
- `__has_feature(ptrauth_returns)` is true if the target uses pointer
  authentication to protect return addresses.
- `__has_feature(ptrauth_calls)` is true if the target uses pointer
  authentication to protect indirect branches. On arm64e this implies
  `__has_feature(ptrauth_returns)`, `__has_feature(ptrauth_intrinsics)`,
  and the `__PTRAUTH__` macro.
- For backwards compatibility purposes `__has_feature(ptrauth_intrinsics)`
  and `__has_feature(ptrauth_qualifier)` are available on arm64e targets.
  These features are synonymous with each other, and are equivalent to testing
  for the `__PTRAUTH__` macro definition. Use of these features should be
  restricted to cases where backwards compatibility is required, and should be
  paired with `defined(__PTRAUTH__)`.

Clang provides several other tests only for historical purposes; for current
purposes they are all equivalent to `ptrauth_calls`.

#### `__ptrauth` qualifier

`__ptrauth(key, address, discriminator)` is an extended type
qualifier which causes so-qualified objects to hold pointers or pointer sized
integers signed using the specified schema rather than the default schema for
such types.

In the current implementation in Clang, the qualified type must be a C pointer
type, either to a function or to an object, or a pointer sized integer. It
currently cannot be an Objective-C pointer type, a C++ reference type, or a
block pointer type; these restrictions may be lifted in the future.

The current implementation in Clang is known to not provide adequate safety
guarantees against the creation of `signing oracles` when assigning data
pointers to `__ptrauth`-qualified gl-values. See the section on [safe
derivation](#safe-derivation) for more information.

The qualifier's operands are as follows:

- `key` - an expression evaluating to a key value from `<ptrauth.h>`; must
  be a constant expression
- `address` - whether to use address diversity (1) or not (0); must be
  a constant expression with one of these two values
- `discriminator` - a constant discriminator; must be a constant expression

See [Discriminators](#discriminators) for more information about discriminators.

Currently the operands must be constant-evaluable even within templates. In the
future this restriction may be lifted to allow value-dependent expressions as
long as they instantiate to a constant expression.

Consistent with the ordinary C/C++ rule for parameters, top-level `__ptrauth`
qualifiers on a parameter (after parameter type adjustment) are ignored when
deriving the type of the function. The parameter will be passed using the
default ABI for the unqualified pointer type.

If `x` is an object of type `__ptrauth(key, address, discriminator) T`,
then the signing schema of the value stored in `x` is a key of `key` and
a discriminator determined as follows:

- if `address` is 0, then the discriminator is `discriminator`;
- if `address` is 1 and `discriminator` is 0, then the discriminator is
  `&x`; otherwise
- if `address` is 1 and `discriminator` is non-zero, then the discriminator
  is `ptrauth_blend_discriminator(&x, discriminator)`; see
  [`ptrauth_blend_discriminator`](#ptrauth-blend-discriminator).

##### Non-triviality from address diversity

Address diversity must impose additional restrictions in order to allow the
implementation to correctly copy values. In C++, a type qualified with address
diversity is treated like a class type with non-trivial copy/move constructors
and assignment operators, with the usual effect on containing classes and
unions. C does not have a standard concept of non-triviality, and so we must
describe the basic rules here, with the intention of imitating the emergent
rules of C++:

- A type may be **non-trivial to copy**.
- A type may also be **illegal to copy**. Types that are illegal to copy are
  always non-trivial to copy.
- A type may also be **address-sensitive**. This includes types that use self
  referencing pointers, data protected by address diversified pointer
  authentication, or other similar concepts.
- A type qualified with a `ptrauth` qualifier or implicit authentication
  schema that requires address diversity is non-trivial to copy and
  address-sensitive.
- An array type is illegal to copy, non-trivial to copy, or address-sensitive
  if its element type is illegal to copy, non-trivial to copy, or
  address-sensitive, respectively.
- A struct type is illegal to copy, non-trivial to copy, or address-sensitive
  if it has a field whose type is illegal to copy, non-trivial to copy, or
  address-sensitive, respectively.
- A union type is both illegal and non-trivial to copy if it has a field whose
  type is non-trivial or illegal to copy.
- A union type is address-sensitive if it has a field whose type is
  address-sensitive.
- A program is ill-formed if it uses a type that is illegal to copy as
  a function parameter, argument, or return type.
- A program is ill-formed if an expression requires a type to be copied that is
  illegal to copy.
- Otherwise, copying a type that is non-trivial to copy correctly copies its
  subobjects.
- Types that are address-sensitive must always be passed and returned
  indirectly. Thus, changing the address-sensitivity of a type may be
  ABI-breaking even if its size and alignment do not change.

### `<ptrauth.h>`

This header defines the following types and operations:

#### `ptrauth_key`

This `enum` is the type of abstract signing keys. In addition to defining
the set of implementation-specific signing keys (for example, Armv8.3 defines
`ptrauth_key_asia`), it also defines some portable aliases for those keys.
For example, `ptrauth_key_function_pointer` is the key generally used for
C function pointers, which will generally be suitable for other
function-signing schemas.

In all the operation descriptions below, key values must be constant values
corresponding to one of the implementation-specific abstract signing keys from
this `enum`.

#### `ptrauth_extra_data_t`

This is a `typedef` of a standard integer type of the correct size to hold
a discriminator value.

In the signing and authentication operation descriptions below, discriminator
values must have either pointer type or integer type. If the discriminator is
an integer, it will be coerced to `ptrauth_extra_data_t`.

#### `ptrauth_blend_discriminator`

```c
ptrauth_blend_discriminator(pointer, integer)
```

Produce a discriminator value which blends information from the given pointer
and the given integer.

Implementations may ignore some bits from each value, which is to say, the
blending algorithm may be chosen for speed and convenience over theoretical
strength as a hash-combining algorithm. For example, arm64e simply overwrites
the high 16 bits of the pointer with the low 16 bits of the integer, which can
be done in a single instruction with an immediate integer.

`pointer` must have pointer type, and `integer` must have integer type. The
result has type `ptrauth_extra_data_t`.

#### `ptrauth_string_discriminator`

```c
ptrauth_string_discriminator(string)
```

Compute a constant discriminator from the given string.

`string` must be a string literal of `char` character type. The result has
type `ptrauth_extra_data_t`.

The result value is never zero and always within range for both the
`__ptrauth` qualifier and `ptrauth_blend_discriminator`.

This can be used in constant expressions.

#### `ptrauth_type_discriminator`

```c
ptrauth_type_discriminator(type)
```

Compute the constant discriminator derived from the given type, as is computed
for automatically type diversified schemas.

`type` must be a type. The result has the type `ptrauth_extra_data_t`.

This can be used in constant expressions.

#### `ptrauth_function_pointer_type_discriminator`

```c
ptrauth_function_pointer_type_discriminator(function_type)
```

Compute the constant discriminator derived from the provided function type, for
use in contexts where the default function authentication schema. If function
pointer type diversity is enabled, this is equivalent to
`ptrauth_type_discriminator(function_type)`, if it is not enabled this is `0`.

`function_type` must be a function type. The result has the type `ptrauth_extra_data_t`.

This can be used in constant expressions.

#### `ptrauth_strip`

```c
ptrauth_strip(signedPointer, key)
```

Given that `signedPointer` matches the layout for signed pointers signed with
the given key, extract the raw pointer from it. This operation does not trap
and cannot fail, even if the pointer is not validly signed.

#### `ptrauth_sign_constant`

```c
ptrauth_sign_constant(pointer, key, discriminator)
```

Return a signed pointer for a constant address in a manner which guarantees
a non-attackable sequence.

`pointer` must be a constant expression of pointer type which evaluates to
a non-null pointer.
`key` must be a constant expression of type `ptrauth_key`.
`discriminator` must be a constant expression of pointer or integer type;
if an integer, it will be coerced to `ptrauth_extra_data_t`.
The result will have the same type as `pointer`.

This can be used in constant expressions.

#### `ptrauth_sign_unauthenticated`

```c
ptrauth_sign_unauthenticated(pointer, key, discriminator)
```

Produce a signed pointer for the given raw pointer without applying any
authentication or extra treatment. This operation is not required to have the
same behavior on a null pointer that the language implementation would.

This is a treacherous operation that can easily result in
`signing oracles`.
Programs should use it seldom and carefully.

#### `ptrauth_auth_and_resign`

```c
ptrauth_auth_and_resign(pointer, oldKey, oldDiscriminator, newKey, newDiscriminator)
```

Authenticate that `pointer` is signed with `oldKey` and
`oldDiscriminator` and then resign the raw-pointer result of that
authentication with `newKey` and `newDiscriminator`.

`pointer` must have pointer type. The result will have the same type as
`pointer`. This operation is not required to have the same behavior on
a null pointer that the language implementation would.

The code sequence produced for this operation must not be directly attackable.
However, if the discriminator values are not constant integers, their
computations may still be attackable. In the future, Clang should be enhanced
to guarantee non-attackability if these expressions are
`safely-derived`.

#### `ptrauth_auth_with_pc_and_resign`

```c
ptrauth_auth_with_pc_and_resign(pointer, oldKey, oldDiscriminator, oldPC, newKey, newDiscriminator)
```

Similar to `ptrauth_auth_and_resign`, but additionally requires that the
original signing schema includes the address of the signing instruction (i.e.
uses `paciasppc` / `pacibsppc` instead of `paciasp` / `pacibsp`). This
authenticates `pointer` signed with `oldKey` and `oldDiscriminator` at
`oldPC`, then resigns the raw-pointer result with `newKey` and
`newDiscriminator`.

Note: `oldKey` must be `ptrauth_key_asia` (IA) or `ptrauth_key_asib` (IB),
as only these keys support PC-based authentication instructions. Data keys
(`ptrauth_key_asda` / `ptrauth_key_asdb`) are not supported.

#### `ptrauth_auth_function`

```c
ptrauth_auth_function(pointer, key, discriminator)
```

Authenticate that `pointer` is signed with `key` and `discriminator` and
re-sign it to the standard schema for a function pointer of its type.

`pointer` must have function pointer type. The result will have the same
type as `pointer`. This operation is not required to have the same behavior
on a null pointer that the language implementation would.

This operation makes the same attackability guarantees as
`ptrauth_auth_and_resign`.

If this operation appears syntactically as the function operand of a call,
Clang guarantees that the call will directly authenticate the function value
using the given schema rather than re-signing to the standard schema.

#### `ptrauth_auth_data`

```c
ptrauth_auth_data(pointer, key, discriminator)
```

Authenticate that `pointer` is signed with `key` and `discriminator` and
remove the signature.

`pointer` must have object pointer type. The result will have the same type
as `pointer`. This operation is not required to have the same behavior on
a null pointer that the language implementation would.

In the future when Clang makes safe derivation guarantees, the result of
this operation should be considered safely-derived.

#### `ptrauth_sign_generic_data`

```c
ptrauth_sign_generic_data(value1, value2)
```

Computes a signature for the given pair of values, incorporating a secret
signing key.

This operation can be used to verify that arbitrary data has not been tampered
with by computing a signature for the data, storing that signature, and then
repeating this process and verifying that it yields the same result. This can
be reasonably done in any number of ways; for example, a library could compute
an ordinary checksum of the data and just sign the result in order to get the
tamper-resistance advantages of the secret signing key (since otherwise an
attacker could reliably overwrite both the data and the checksum).

`value1` and `value2` must be either pointers or integers. If the integers
are larger than `uintptr_t` then data not representable in `uintptr_t` may
be discarded.

The result will have type `ptrauth_generic_signature_t`, which is an integer
type. Implementations are not required to make all bits of the result equally
significant; in particular, some implementations are known to not leave
meaningful data in the low bits.

#### Standard `__ptrauth` qualifiers

`<ptrauth.h>` additionally provides several macros which expand to
`__ptrauth` qualifiers for common ABI situations.

For convenience, these macros expand to nothing when pointer authentication is
disabled.

These macros can be found in the header; some details of these macros may be
unstable or implementation-specific.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/PointerAuthentication.html. Licence: Apache-2.0 with LLVM exceptions.

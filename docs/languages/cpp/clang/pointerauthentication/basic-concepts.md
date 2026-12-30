# Pointer Authentication: Basic concepts

The simple address of an object or function is a **raw pointer**. A raw
pointer can be **signed** to produce a **signed pointer**. A signed pointer
can be then **authenticated** in order to verify that it was **validly signed**
and extract the original raw pointer. These terms reflect the most likely
implementation technique: computing and storing a cryptographic signature along
with the pointer.

An **abstract signing key** is a name which refers to a secret key which is
used to sign and authenticate pointers. The concrete key value for a
particular name is consistent throughout a process.

A **discriminator** is an arbitrary value used to **diversify** signed pointers
so that one validly-signed pointer cannot simply be copied over another.
A discriminator is simply opaque data of some implementation-defined size that
is included in the signature as a salt (see [Discriminators](#discriminators) for details.)

Nearly all aspects of pointer authentication use just these two primary
operations:

- `sign(raw_pointer, key, discriminator)` produces a signed pointer given
  a raw pointer, an abstract signing key, and a discriminator.
- `auth(signed_pointer, key, discriminator)` produces a raw pointer given
  a signed pointer, an abstract signing key, and a discriminator.

`auth(sign(raw_pointer, key, discriminator), key, discriminator)` must
succeed and produce `raw_pointer`. `auth` applied to a value that was
ultimately produced in any other way is expected to fail, which halts the
program either:

- immediately, on implementations that enforce `auth` success (e.g., when
  using compiler-generated `auth` failure checks, or Armv8.3 with the FPAC
  extension), or
- when the resulting pointer value is used, on implementations that don't.

However, regardless of the implementation's handling of `auth` failures, it
is permitted for `auth` to fail to detect that a signed pointer was not
produced in this way, in which case it may return anything; this is what makes
pointer authentication a probabilistic mitigation rather than a perfect one.

There are two secondary operations which are required only to implement certain
intrinsics in `<ptrauth.h>`:

- `strip(signed_pointer, key)` produces a raw pointer given a signed pointer
  and a key without verifying its validity, unlike `auth`. This is useful
  for certain kinds of tooling, such as crash backtraces; it should generally
  not be used in the basic language ABI except in very careful ways.
- `sign_generic(value)` produces a cryptographic signature for arbitrary
  data, not necessarily a pointer. This is useful for efficiently verifying
  that non-pointer data has not been tampered with.

Whenever any of these operations is called for, the key value must be known
statically. This is because the layout of a signed pointer may vary according
to the signing key. (For example, in Armv8.3, the layout of a signed pointer
depends on whether Top Byte Ignore (TBI) is enabled, which can be set
independently for I and D keys.)

The following details are all implementation-defined:

- the nature of a signed pointer
- the size of a discriminator
- the number and nature of the signing keys
- the implementation of the `sign`, `auth`, `strip`, and `sign_generic`
  operations

While the use of the terms "sign" and "signed pointer" suggest the use of
a cryptographic signature, other implementations may be possible. See
[Alternative implementations](#alternative-implementations) for an exploration of implementation options.

### Discriminators

A discriminator is arbitrary extra data which alters the signature calculated
for a pointer. When two pointers are signed differently --- either with
different keys or with different discriminators --- an attacker cannot simply
replace one pointer with the other.

To use standard cryptographic terminology, a discriminator acts as a
[salt](<https://en.wikipedia.org/wiki/Salt_(cryptography)>) in the signing of a
pointer, and the key data acts as a
[pepper](<https://en.wikipedia.org/wiki/Pepper_(cryptography)>). That is,
both the discriminator and key data are ultimately just added as inputs to the
signing algorithm along with the pointer, but they serve significantly
different roles. The key data is a common secret added to every signature,
whereas the discriminator is a value that can be derived from
the context in which a specific pointer is signed. However, unlike a password
salt, it's important that discriminators be *independently* derived from the
circumstances of the signing; they should never simply be stored alongside
a pointer. Discriminators are then re-derived in authentication operations.

The intrinsic interface in `<ptrauth.h>` allows an arbitrary discriminator
value to be provided, but can only be used when running normal code. The
discriminators used by language ABIs must be restricted to make it feasible for
the loader to sign pointers stored in global memory without needing excessive
amounts of metadata. Under these restrictions, a discriminator may consist of
either or both of the following:

- The address at which the pointer is stored in memory. A pointer signed with
  a discriminator which incorporates its storage address is said to have
  **address diversity**. In general, using address diversity means that
  a pointer cannot be reliably copied by an attacker to or from a different
  memory location. However, an attacker may still be able to attack a larger
  call sequence if they can alter the address through which the pointer is
  accessed. Furthermore, some situations cannot use address diversity because
  of language or other restrictions.
- A constant integer, called a **constant discriminator**. A pointer signed
  with a non-zero constant discriminator is said to have **constant
  diversity**. If the discriminator is specific to a single declaration, it is
  said to have **declaration diversity**; if the discriminator is specific to
  a type of value, it is said to have **type diversity**. For example, C++
  v-tables on arm64e sign their component functions using a hash of their
  method names and signatures, which provides declaration diversity; similarly,
  C++ member function pointers sign their invocation functions using a hash of
  the member pointer type, which provides type diversity.

The implementation may need to restrict constant discriminators to be
significantly smaller than the full size of a discriminator. For example, on
arm64e, constant discriminators are only 16-bit values. This is believed to
not significantly weaken the mitigation, since collisions remain uncommon.

The algorithm for blending a constant discriminator with a storage address is
implementation-defined.

### Signing schemas

Correct use of pointer authentication requires the signing code and the
authenticating code to agree about the **signing schema** for the pointer:

- the abstract signing key with which the pointer should be signed and
- an algorithm for computing the discriminator.

As described in the section above on [Discriminators](#discriminators), in most situations, the
discriminator is produced by taking a constant discriminator and optionally
blending it with the storage address of the pointer. In these situations, the
signing schema breaks down even more simply:

- the abstract signing key,
- a constant discriminator, and
- whether to use address diversity.

It is important that the signing schema be independently derived at all signing
and authentication sites. Preferably, the schema should be hard-coded
everywhere it is needed, but at the very least, it must not be derived by
inspecting information stored along with the pointer. See the section on
[Attacks on pointer authentication](#attacks-on-pointer-authentication) for more information.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/PointerAuthentication.html. Licence: Apache-2.0 with LLVM exceptions.

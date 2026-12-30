# Pointer Authentication: Language ABI

This section describes the pointer-authentication ABI currently implemented in
Clang for the Apple arm64e target. As other targets adopt pointer
authentication, this section should be generalized to express their ABIs as
well.

### Key assignments

ARMv8.3 provides four abstract signing keys: `IA`, `IB`, `DA`, and `DB`.
The architecture designates `IA` and `IB` for signing code pointers and
`DA` and `DB` for signing data pointers; this is reinforced by two
properties:

- The ISA provides instructions that perform combined auth+call and auth+load
  operations; these instructions can only use the `I` keys and `D` keys,
  respectively.
- AArch64's TBI feature can be separately enabled for code pointers (controlling
  whether indirect-branch instructions ignore those bits) and data pointers
  (controlling whether memory-access instructions) ignore those bits. If TBI is
  enabled for a kind of pointer, the sign and auth operations preserve the TBI
  bits when signing with an associated keys (at the cost of shrinking the number
  of available signing bits by 8).

arm64e then further subdivides the keys as follows:

- The `A` keys are used for primarily "global" purposes like signing v-tables
  and function pointers. These keys are sometimes called *process-independent*
  or *cross-process* because on existing OSes they are not changed when changing
  processes, although this is not a platform guarantee.
- The `B` keys are used for primarily "local" purposes like signing return
  addresses. These keys are sometimes called *process-specific* because they
  are typically different between processes. However, they are in fact shared
  across processes in one situation: systems which provide `fork` cannot
  change these keys in the child process; they can only be changed during
  `exec`.

### Implementation-defined algorithms and quantities

The cryptographic hash algorithm used to compute signatures in ARMv8.3 is a
private detail of the hardware implementation.

arm64e restricts constant discriminators (used in `__ptrauth` and
`ptrauth_blend_discriminator`) to the range from 0 to 65535, inclusive. A 0
discriminator generally signifies that no blending is required; see the
documentation for `ptrauth_blend_discriminator`. This range is somewhat
narrow but has two advantages:

- The AArch64 ISA allows an arbitrary 16-bit immediate to be written over the
  top 16 bits of a register in a single instruction:

  ```asm
  movk xN, #0x4849, LSL 48
  ```

  This is ideal for the discriminator blending operation because it adds minimal
  code-size overhead and avoids overwriting any interesting bits from the
  pointer. Blending in a wider constant discriminator would either clobber
  interesting bits (e.g. if it was loaded with `movk xN, #0x4c4f, LSL 32`) or
  require significantly more code (e.g. if the discriminator was loaded with a
  `mov+bfi` sequence).

- It is possible to pack a 16-bit discriminator into loader metadata with
  minimal compromises, whereas a wider discriminator would require extra
  metadata storage and therefore significantly impact load times.

The string hash used by `ptrauth_string_discriminator` is a 64-bit SipHash-2-4
using the constant seed `b5d4c9eb79104a796fec8b1b428781d4` (big-endian), with
the result reduced by modulo to the range of non-zero discriminators (i.e.
`(rawHash % 65535) + 1`).

### Return addresses

The kernel must ensure that attackers cannot replace LR due to an asynchronous
exception; see [Register clobbering](#register-clobbering). If this is done by generally protecting
LR, then functions which don't spill LR to the stack can avoid signing it
entirely. Otherwise, the return address must be signed; on arm64e it is signed
with the `IB` key using the stack pointer on entry as the discriminator.

Protecting return addresses is of such particular importance that the `IB` key
is almost entirely reserved for this purpose.

### Global offset tables

The global offset table (GOT) is not part of the language ABI, but it is a
common implementation technique for dynamic linking which deserves special
discussion here.

Whenever possible, signed pointers should be materialized directly in code
rather than via the GOT, e.g. using an `adrp+add+pac` sequence on ARMv8.3.
This decreases the amount of work necessary at load time to initialize the GOT,
but more importantly, it defines away the potential for several attacks:

- Attackers cannot change instructions, so there is no way to cause this code
  sequence to materialize a different pointer, whereas an access via the GOT
  always has *at minimum* a probabilistic chance to be the target of successful
  [substitution attacks](#substitution-attacks).
- The GOT is a dense pool of fixed pointers at a fixed offset relative to code;
  attackers can search this pool for useful pointers that can be used in
  [substitution attacks](#substitution-attacks), whereas pointers that are only materialized directly
  are not so easily available.
- Similarly, attackers can use `access path attacks` to replace a pointer to a
  signed pointer with a pointer to the GOT if the signing schema used within the
  GOT happens to be the same as the original pointer. This kind of collision
  becomes much less likely to be useful the fewer pointers are in the GOT in the
  first place.

If this can be done for a symbol, then the compiler need only ensure that it
materializes the signed pointer using registers that are safe against
[register clobbering](#register-clobbering).

However, many symbols can only be accessed via the GOT, e.g. because they
resolve to definitions outside of the current image. In this case, care must
be taken to ensure that using the GOT does not introduce weaknesses.

- If the entire GOT can be mapped read-only after loading, then no signing is
  required within the GOT. In fact, not signing pointers in the GOT is
  preferable in this case because it makes the GOT useless for the harvesting
  and access-path attacks above. Storing raw pointers in this way is usually
  extremely unsafe, but for the special case of an immutable GOT entry it's fine
  because the GOT is always accessed via an address that is directly
  materialized in code and thus provably unattackable. (But see [Remapping](#remapping).)
- Otherwise, GOT entries which are used for producing a signed pointer constant
  must be signed. The signing schema used in the GOT need not match the target
  signing schema for the signed constant. To counteract the threats of
  substitution attacks, it's best if GOT entries can be signed with address
  diversity. Using a good constant discriminator as well (perhaps derived from
  the symbol name) can make it less useful to use a pointer to the GOT as the
    replacement in an `access path attack`.

In either case, the compiler must ensure that materializing the address of a GOT
entry as part of producing a signed pointer constant is not vulnerable to
[register clobbering](#register-clobbering). If the linker also generates code for this, e.g. for
call stubs, this generated code must take the same precautions.

### Dynamic symbol lookup

On platforms that support dynamically loading or resolving symbols it is
necessary for them to define the pointer authentication semantics of the APIs
provided to perform such lookups. While the platform may choose to reply
unsigned pointers from such function and rely on the caller performing the
initial signing, doing so creates the opportunity for caller side errors that
create `signing oracles`.

On arm64e the `dlsym` function is used to resolve a symbol at runtime. If the
resolved symbol is a function or other code pointer the returned pointer is
signed using the default function signing schema described in
`C function pointers`. If the resolved symbol is not a code pointer it is
returned as an unsigned pointer.

### C function pointers

On arm64e, C function pointers are currently signed with the `IA` key without
address diversity and with a constant discriminator of 0.

The C and C++ standards do not permit C function pointers to be signed with
address diversity by default: in C++ terms, function pointer types are required
to be trivially copyable, which means they must be copyable with `memcpy`.

The use of a uniform constant discriminator greatly simplifies the adoption of
arm64e, but it is a significant weakness in the mitigation because it allows any
C function pointer to be replaced with another. Clang supports
`-fptrauth-function-pointer-type-discrimination`, which enables a variant ABI
that uses type discrimination for function pointers. When generating the type
based discriminator for a function type all primitive integer types are
considered equivalent due to the prevalence of mismatching integer parameter
types in real world code. Type discrimination of function pointers is
ABI-incompatible with the standard arm64e ABI, but it can be used in constrained
contexts such as embedded systems or in code that does not require function
pointer interoperation with the standard ABI (e.g. because it does not pass
function pointers back and forth, or only does so through
`__ptrauth`-qualified l-values).

### C++ virtual tables

By default the pointer to a C++ virtual table is currently signed with the
`DA` key, address diversity, and a constant discriminator equal to the string
hash (see [`ptrauth_string_discriminator`](#ptrauth-string-discriminator)) of the mangled v-table identifier
of the primary base class for the v-table. To support existing code or ABI
constraints it is possible to use the `ptrauth_vtable_pointer` attribute to
override the schema used for the v-table pointer of the base type of
polymorphic class hierarchy. This attribute permits the configuration of the
key, address diversity mode, and any extra constant discriminator to be used.

Like object v-table pointers, pointers to virtual tables stored in VTTs are
signed with the `DA` key. By default, no additional address or type
discrimination is applied. When `-fptrauth-vtt-vtable-pointer-discrimination`
is enabled, they are additionally discriminated by address and/or type,
as controlled by the `-fptrauth-vtable-pointer-{address,type}-discrimination`
options. Address discrimination uses the address of the corresponding VTT entry.
Type discrimination uses the string hash (see [`ptrauth_string_discriminator`](#ptrauth-string-discriminator))
of the mangled v-table identifier of the current class with an appended `_VTT`
suffix. Unlike object v-table pointers, explicit schema customization for VTT
entries is currently not supported.

Virtual functions in a C++ virtual table are signed with the `IA` key, address
diversity, and a constant discriminator equal to the string hash (see
[`ptrauth_string_discriminator`](#ptrauth-string-discriminator)) of the mangled name of the function which
originally gave rise to the v-table slot.

### C++ dynamic_cast

C++'s `dynamic_cast` presents a difficulty relative to other polymorphic
languages that have a
`top type <https://en.wikipedia.org/wiki/Any_type>` as the use of declaration
diversity for v-table pointers results in distinct signing schemas for each
isolated type hierarchy. As a result it is not possible for the Itanium ABI
defined `__dynamic_cast` entry point to directly authenticate the v-table
pointer of the provided object.

The current implementation uses a forced authentication of the subject object's
v-table prior to invoking `__dynamic_cast` to partially verify that the
object's vtable is valid. The `__dynamic_cast` implementation currently relies
on this caller side check to limit the substitutability of the v-table pointer
with an incorrect or invalid v-table. The subsequent implementation of the
dynamic cast algorithm is built on pointer auth protected `type_info` objects.

In future a richer solution may be developed to support vending the correct
authentication schema directly to the `dynamic_cast` implementation.

### C++ std::type_info v-table pointers

The v-table pointer of the `std::type_info` type is signed with the `DA` key
and no additional diversity.

### C++ member function pointers

A member function pointer is signed with the `IA` key, no address diversity,
and a constant discriminator equal to the string hash
(see [`ptrauth_string_discriminator`](#ptrauth-string-discriminator)) of the member pointer type. Address
diversity is not permitted by C++ for member function pointers because they must
be trivially-copyable types.

The Itanium C++ ABI specifies that member function pointers to virtual functions
simply store an offset to the correct v-table slot. This ABI cannot be used
securely with pointer authentication because there is no safe place to store the
constant discriminator for the target v-table slot: if it's stored with the
offset, an attacker can simply overwrite it with the right discriminator for the
offset. Even if the programmer never uses pointers to virtual functions, the
existence of this code path makes all member function pointer dereferences
insecure.

arm64e changes this ABI so that virtual function pointers are stored using
dispatch thunks with vague linkage. Because arm64e supports interoperation with
`arm64` code when pointer authentication is disabled, an arm64e member
function pointer dereference still recognizes the virtual-function
representation but uses an bogus discriminator on that path that should always
trap if pointer authentication is enabled dynamically.

The use of dispatch thunks means that `==` on member function pointers is no
longer reliable for virtual functions, but this is acceptable because the
standard makes no guarantees about it in the first place.

The use of dispatch thunks also is required to support declaration specific
authentication schemas for v-table pointers.

### C++ mangling

When the `__ptrauth` qualifier appears in a C++ mangled name,
it is mangled as a vendor qualifier with the signature
`U9__ptrauthILj<key>ELb<addressDiscriminated>ELj<extraDiscriminator>EE`.

e.g. `int * __ptrauth(1, 0, 1234)` will be mangled as
`U9__ptrauthILj1ELb0ELj1234EE`.

If the vtable pointer authentication scheme of a polymorphic class is overridden
we mangle the override information with the vendor qualifier
`__vtptrauth(int key, bool addressDiscriminated, unsigned extraDiscriminator)`,
where the extra discriminator is the explicit value the specified discrimination
mode evalutes to.

### Blocks

Block pointers are data pointers which must interoperate with the ObjC `id` type
and therefore cannot be signed themselves. As blocks conform to the ObjC `id`
type, they contain an `isa` pointer signed as described
`below`.

The invocation pointer in a block is signed with the `IA` key using address
diversity and a constant discriminator of 0. Using a uniform discriminator is
seen as a weakness to be potentially improved, but this is tricky due to the
subtype polymorphism directly permitted for blocks.

Block descriptors and `__block` variables can contain pointers to functions
that can be used to copy or destroy the object. These functions are signed with
the `IA` key, address diversity, and a constant discriminator of 0. The
structure of block descriptors is under consideration for improvement.

### Objective-C runtime

In addition to the compile time ABI design, the Objective-C runtime provides
additional protection to methods and other metadata that have been loaded into
the Objective-C method cache; this protection is private to the runtime.

### Objective-C methods

Objective-C method lists sign methods with the `IA` key using address
diversity and a constant discriminator of 0. Using a uniform constant
discriminator is believed to be acceptable because these tables are only
accessed internally to the Objective-C runtime.

### Objective-C class method list pointer

The method list pointer in Objective-C classes are signed with the `DA` key
using address diversity, and a constant discriminator of 0xC310.

### Objective-C class read-only data pointer

The read-only data pointer in Objective-C classes are signed with the `DA` key
using address diversity, and a constant discriminator of 0x61F8.

### Objective-C `isa` and `super` pointers

An Objective-C object's `isa` and `super` pointers are both signed with
the `DA` key using address diversity and constant discriminators of 0x6AE1
and 0x25DA respectively.

### Objective-C `SEL` pointers

By default, the type of an Objective-C instance variable of type `SEL`, when
the qualifiers do not include an explicit `__ptrauth` qualifier, is adjusted
to be qualified with `__ptrauth(ptrauth_key_asdb, 1, 0x57C2)`.

This provides a measure of implicit at-rest protection to Objective-C classes
that store selectors, as in the common target-action design pattern. This
prevents attackers from overriding the selector to invoke an arbitrary different
method, which is a major attack vector in Objective-C. Since `SEL` values are
not normally passed around as signed pointers, there is a
`signing oracle` associated with the initialization of the
ivar, but the use of address and constant diversity limit the risks.

The implicit qualifier means that the type of the ivar does not match its
declaration, which can cause type errors if the address of the ivar is taken:

```ObjC
@interface A : NSObject {
  SEL _s;
}
@end

void f(SEL *);

@implementation A
-(void)g
{
   f(&_s);
}
@end
```

To fix such a mismatch the schema macro from `<ptrauth.h>`:

```ObjC
#include <ptrauth.h>

void f(SEL __ptrauth_objc_sel*);
```

or less safely, and introducing the possibility of an
`signing or authentication oracle`, an unauthenticated
temporary may be used as intermediate storage.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/PointerAuthentication.html. Licence: Apache-2.0 with LLVM exceptions.

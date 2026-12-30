# Pointer Authentication: Alternative implementations

### Signature storage

It is not critical for the security of pointer authentication that the
signature be stored "together" with the pointer, as it is in Armv8.3. An
implementation could just as well store the signature in a separate word, so
that the `sizeof` a signed pointer would be larger than the `sizeof` a raw
pointer.

Storing the signature in the high bits, as Armv8.3 does, has several trade-offs:

- Disadvantage: there are substantially fewer bits available for the signature,
  weakening the mitigation by making it much easier for an attacker to simply
  guess the correct signature.
- Disadvantage: future growth of the address space will necessarily further
  weaken the mitigation.
- Advantage: memory layouts don't change, so it's possible for
  pointer-authentication-enabled code (for example, in a system library) to
  efficiently interoperate with existing code, as long as pointer
  authentication can be disabled dynamically.
- Advantage: the size of a signed pointer doesn't grow, which might
  significantly increase memory requirements, code size, and register pressure.
- Advantage: the size of a signed pointer is the same as a raw pointer, so
  generic APIs which work in types like `void *` (such as `dlsym`) can still
  return signed pointers. This means that clients of these APIs will not
  require insecure code in order to correctly receive a function pointer.

### Hashing vs. encrypting pointers

Armv8.3 implements `sign` by computing a cryptographic hash and storing that
in the spare bits of the pointer. This means that there are relatively few
possible values for the valid signed pointer, since the bits corresponding to
the raw pointer are known. Together with an `auth` oracle, this can make it
computationally feasible to discover the correct signature with brute force.
(The implementation should of course endeavor not to introduce `auth`
oracles, but this can be difficult, and attackers can be devious.)

If the implementation can instead *encrypt* the pointer during `sign` and
*decrypt* it during `auth`, this brute-force attack becomes far less
feasible, even with an `auth` oracle. However, there are several problems
with this idea:

- It's unclear whether this kind of encryption is even possible without
  increasing the storage size of a signed pointer. If the storage size can be
  increased, brute-force attacks can be equally well mitigated by simply storing
  a larger signature.
- It would likely be impossible to implement a `strip` operation, which might
  make debuggers and other out-of-process tools far more difficult to write, as
  well as generally making primitive debugging more challenging.
- Implementations can benefit from being able to extract the raw pointer
  immediately from a signed pointer. An Armv8.3 processor executing an
  `auth`-and-load instruction can perform the load and `auth` in parallel;
  a processor which instead encrypted the pointer would be forced to perform
  these operations serially.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/PointerAuthentication.html. Licence: Apache-2.0 with LLVM exceptions.

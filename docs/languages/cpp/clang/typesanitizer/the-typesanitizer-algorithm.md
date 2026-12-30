# TypeSanitizer: The TypeSanitizer Algorithm

For each TBAA type-access descriptor, encoded in LLVM IR using TBAA Metadata, the instrumentation
pass generates descriptor tables. Thus there is a unique pointer to each type (and access descriptor).
These tables are comdat (except for anonymous-namespace types), so the pointer values are unique
across the program.

The descriptors refer to other descriptors to form a type aliasing tree, like how LLVM's TBAA data
does.

The runtime uses 8 bytes of shadow memory, the size of the pointer to the type descriptor, for
every byte of accessed data in the program. The first byte of a type will have its shadow memory
be set to the pointer to its type descriptor. Aside from that, there are some other values it may be.

- 0 is used to represent an unknown type
- Negative numbers represent an interior byte: A byte inside a type that is not the first one. As an
  example, a value of -2 means you are in the third byte of a type.

The Instrumentation first checks for an exact match between the type of the current access and the
type for that address in the shadow memory. This can quickly be done by checking pointer values. If
it matches, it checks the remaining shadow memory of the type to ensure they are the correct negative
numbers. If this fails, it calls the "slow path" check. If the exact match fails, we check to see if
the value, and the remainder of the shadow bytes, is 0. If they are, we can set the shadow memory to
the correct type descriptor pointer for the first byte, and the correct negative numbers for the rest
of the type's shadow.

If the type in shadow memory is neither an exact match nor 0, we call the slower runtime check. It
uses the full TBAA algorithm, just as the compiler does, to determine when two types are permitted to
alias.

The instrumentation pass inserts calls to the memset intrinsic to set the memory updated by memset,
memcpy, and memmove, as well as allocas/byval (and for lifetime.start/end) to reset the shadow memory
to reflect that the type is now unknown. The runtime intercepts memset, memcpy, etc. to perform the
same function for the library calls.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/TypeSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.

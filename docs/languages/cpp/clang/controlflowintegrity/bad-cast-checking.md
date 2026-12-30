# Control Flow Integrity: Bad Cast Checking

This scheme checks that pointer casts are made to an object of the correct
dynamic type; that is, the dynamic type of the object must be a derived class
of the pointee type of the cast. The checks are currently only introduced
where the class being cast to is a polymorphic class.

Bad casts are not in themselves control flow integrity violations, but they
can also create security vulnerabilities, and the implementation uses many
of the same mechanisms.

There are two types of bad cast that may be forbidden: bad casts
from a base class to a derived class (which can be checked with
`-fsanitize=cfi-derived-cast`), and bad casts from a pointer of
type `void*` or another unrelated type (which can be checked with
`-fsanitize=cfi-unrelated-cast`).

The difference between these two types of casts is that the first is defined
by the C++ standard to produce an undefined value, while the second is not
in itself undefined behavior (it is well defined to cast the pointer back
to its original type) unless the object is uninitialized and the cast is a
`static_cast` (see C++14 [basic.life]p5).

If a program as a matter of policy forbids the second type of cast, that
restriction can normally be enforced. However it may in some cases be necessary
for a function to perform a forbidden cast to conform with an external API
(e.g. the `allocate` member function of a standard library allocator). Such
functions may be `ignored`.

For this scheme to work, all translation units containing the definition
of a virtual member function (whether inline or not), other than members
of `ignored` types or types with public `LTO
visibility`, must be compiled with `-flto` or `-flto=thin`
enabled and be statically linked into the program.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ControlFlowIntegrity.html. Licence: Apache-2.0 with LLVM exceptions.

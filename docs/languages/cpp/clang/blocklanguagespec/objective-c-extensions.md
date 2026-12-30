# Language Specification for Blocks: Objective-C Extensions

Objective-C extends the definition of a Block reference type to be
that also of id. A variable or expression of Block type may be
messaged or used as a parameter wherever an id may be. The converse is
also true. Block references may thus appear as properties and are
subject to the assign, retain, and copy attribute logic that is
reserved for objects.

All Blocks are constructed to be Objective-C objects regardless of
whether the Objective-C runtime is operational in the program or
not. Blocks using automatic (stack) memory are objects and may be
messaged, although they may not be assigned into `__weak` locations
if garbage collection is enabled.

Within a Block literal expression within a method definition
references to instance variables are also imported into the lexical
scope of the compound statement. These variables are implicitly
qualified as references from self, and so self is imported as a const
copy. The net effect is that instance variables can be mutated.

The `Block_copy` operator retains all objects held in
variables of automatic storage referenced within the Block expression
(or forms strong references if running under garbage collection).
Object variables of `__block` storage type are assumed to hold
normal pointers with no provision for retain and release messages.

Foundation defines (and supplies) `-copy` and `-release` methods for
Blocks.

In the Objective-C and Objective-C++ languages, we allow the
`__weak` specifier for `__block` variables of object type. If
garbage collection is not enabled, this qualifier causes these
variables to be kept without retain messages being sent. This
knowingly leads to dangling pointers if the Block (or a copy) outlives
the lifetime of this object.

In garbage collected environments, the `__weak` variable is set to
nil when the object it references is collected, as long as the
`__block` variable resides in the heap (either by default or via
`Block_copy()`). The initial Apple implementation does in fact
start `__block` variables on the stack and migrate them to the heap
only as a result of a `Block_copy()` operation.

It is a runtime error to attempt to assign a reference to a
stack-based Block into any storage marked `__weak`, including
`__weak` `__block` variables.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/BlockLanguageSpec.html. Licence: Apache-2.0 with LLVM exceptions.

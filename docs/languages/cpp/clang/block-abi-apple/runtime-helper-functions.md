# Block Implementation Specification: Runtime Helper Functions

The runtime helper functions are described in
`/usr/local/include/Block_private.h`. To summarize their use, a `Block`
requires copy/dispose helpers if it imports any block variables, `__block`
storage variables, `__attribute__((NSObject))` variables, or C++ `const`
copied objects with constructor/destructors. The (1\<<26) bit is set and
functions are generated.

The block copy helper function should, for each of the variables of the type
mentioned above, call:

```c
_Block_object_assign(&dst->target, src->target, BLOCK_FIELD_<apropos>);
```

in the copy helper and:

```c
_Block_object_dispose(->target, BLOCK_FIELD_<apropos>);
```

in the dispose helper where `<apropos>` is:

```c
enum {
    BLOCK_FIELD_IS_OBJECT   =  3,  // id, NSObject, __attribute__((NSObject)), block, ...
    BLOCK_FIELD_IS_BLOCK    =  7,  // a block variable
    BLOCK_FIELD_IS_BYREF    =  8,  // the on stack structure holding the __block variable

    BLOCK_FIELD_IS_WEAK     = 16,  // declared __weak

    BLOCK_BYREF_CALLER      = 128, // called from byref copy/dispose helpers
};
```

and of course the constructors/destructors for `const` copied C++ objects.

The `block_byref` data structure similarly requires copy/dispose helpers for
block variables, `__attribute__((NSObject))` variables, or C++ `const`
copied objects with constructor/destructors, and again the (1\<<26) bit is set
and functions are generated in the same manner.

Under ObjC we allow `__weak` as an attribute on `__block` variables, and
this causes the addition of `BLOCK_FIELD_IS_WEAK` orred onto the
`BLOCK_FIELD_IS_BYREF` flag when copying the `block_byref` structure in the
`Block` copy helper, and onto the `BLOCK_FIELD_<apropos>` field within the
`block_byref` copy/dispose helper calls.

The prototypes, and summary, of the helper functions are:

```c
/* Certain field types require runtime assistance when being copied to the
   heap.  The following function is used to copy fields of types: blocks,
   pointers to byref structures, and objects (including
   __attribute__((NSObject)) pointers.  BLOCK_FIELD_IS_WEAK is orthogonal to
   the other choices which are mutually exclusive.  Only in a Block copy
   helper will one see BLOCK_FIELD_IS_BYREF.
*/
void _Block_object_assign(void *destAddr, const void *object, const int flags);

/* Similarly a compiler generated dispose helper needs to call back for each
   field of the byref data structure.  (Currently the implementation only
   packs one field into the byref structure but in principle there could be
   more).  The same flags used in the copy helper should be used for each
   call generated to this function:
*/
void _Block_object_dispose(const void *object, const int flags);
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Block-ABI-Apple.html. Licence: Apache-2.0 with LLVM exceptions.

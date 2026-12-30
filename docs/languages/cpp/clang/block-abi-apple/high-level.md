# Block Implementation Specification: High Level

The ABI of `Blocks` consists of their layout and the runtime functions required
by the compiler. A `Block` of type `R (^)(P...)` consists of a structure of
the following form:

```c
struct Block_literal_1 {
    void *isa; // initialized to &_NSConcreteStackBlock or &_NSConcreteGlobalBlock
    int flags;
    int reserved;
    R (*invoke)(struct Block_literal_1 *, P...);
    struct Block_descriptor_1 {
        unsigned long int reserved;     // NULL
        unsigned long int size;         // sizeof(struct Block_literal_1)
        // optional helper functions
        void (*copy_helper)(void *dst, void *src);     // IFF (1<<25)
        void (*dispose_helper)(void *src);             // IFF (1<<25)
        // required ABI.2010.3.16
        const char *signature;                         // IFF (1<<30)
    } *descriptor;
    // imported variables
};
```

The following flags bits are in use thusly for a possible ABI.2010.3.16:

```c
enum {
    // Set to true on blocks that have captures (and thus are not true
    // global blocks) but are known not to escape for various other
    // reasons. For backward compatibility with old runtimes, whenever
    // BLOCK_IS_NOESCAPE is set, BLOCK_IS_GLOBAL is set too. Copying a
    // non-escaping block returns the original block and releasing such a
    // block is a no-op, which is exactly how global blocks are handled.
    BLOCK_IS_NOESCAPE      =  (1 << 23),

    BLOCK_HAS_COPY_DISPOSE =  (1 << 25),
    BLOCK_HAS_CTOR =          (1 << 26), // helpers have C++ code
    BLOCK_IS_GLOBAL =         (1 << 28),
    BLOCK_HAS_STRET =         (1 << 29), // IFF BLOCK_HAS_SIGNATURE
    BLOCK_HAS_SIGNATURE =     (1 << 30),
};
```

In 10.6.ABI the (1\<<29) was usually set and was always ignored by the runtime -
it had been a transitional marker that did not get deleted after the
transition. This bit is now paired with (1\<<30), and represented as the pair
(3\<<29), for the following combinations of valid bit settings, and their
meanings:

```c
switch (flags & (3<<29)) {
  case (0<<29):      10.6.ABI, no signature field available
  case (1<<29):      10.6.ABI, no signature field available
  case (2<<29): ABI.2010.3.16, regular calling convention, presence of signature field
  case (3<<29): ABI.2010.3.16, stret calling convention, presence of signature field,
}
```

The signature field is not always populated.

The following discussions are presented as 10.6.ABI otherwise.

`Block` literals may occur within functions where the structure is created in
stack local memory. They may also appear as initialization expressions for
`Block` variables of global or `static` local variables.

When a `Block` literal expression is evaluated the stack based structure is
initialized as follows:

1. A `static` descriptor structure is declared and initialized as follows:

   a. The `invoke` function pointer is set to a function that takes the
      `Block` structure as its first argument and the rest of the arguments (if
      any) to the `Block` and executes the `Block` compound statement.

   b. The `size` field is set to the size of the following `Block` literal
      structure.

   c. The `copy_helper` and `dispose_helper` function pointers are set to
      respective helper functions if they are required by the `Block` literal.

2. A stack (or global) `Block` literal data structure is created and
   initialized as follows:

   a. The `isa` field is set to the address of the external
   `_NSConcreteStackBlock`, which is a block of uninitialized memory supplied
   in `libSystem`, or `_NSConcreteGlobalBlock` if this is a static or file
   level `Block` literal.

   b. The `flags` field is set to zero unless there are variables imported
   into the `Block` that need helper functions for program level
   `Block_copy()` and `Block_release()` operations, in which case the
     `(1<<25)` flags bit is set.

As an example, the `Block` literal expression:

```c
^ { printf("hello world\n"); }
```

would cause the following to be created on a 32-bit system:

```c
struct __block_literal_1 {
    void *isa;
    int flags;
    int reserved;
    void (*invoke)(struct __block_literal_1 *);
    struct __block_descriptor_1 *descriptor;
};

void __block_invoke_1(struct __block_literal_1 *_block) {
    printf("hello world\n");
}

static struct __block_descriptor_1 {
    unsigned long int reserved;
    unsigned long int Block_size;
} __block_descriptor_1 = { 0, sizeof(struct __block_literal_1) };
```

and where the `Block` literal itself appears:

```c
struct __block_literal_1 _block_literal = {
     &_NSConcreteStackBlock,
     (1<<29), <uninitialized>,
     __block_invoke_1,
     &__block_descriptor_1
};
```

A `Block` imports other `Block` references, `const` copies of other
variables, and variables marked `__block`. In Objective-C, variables may
additionally be objects.

When a `Block` literal expression is used as the initial value of a global
or `static` local variable, it is initialized as follows:

```c
struct __block_literal_1 __block_literal_1 = {
      &_NSConcreteGlobalBlock,
      (1<<28)|(1<<29), <uninitialized>,
      __block_invoke_1,
      &__block_descriptor_1
};
```

that is, a different address is provided as the first value and a particular
(1\<<28) bit is set in the `flags` field, and otherwise it is the same as for
stack based `Block` literals. This is an optimization that can be used for
any `Block` literal that imports no `const` or `__block` storage
variables.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Block-ABI-Apple.html. Licence: Apache-2.0 with LLVM exceptions.

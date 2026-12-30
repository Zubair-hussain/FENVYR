# Language Specification for Blocks: C++ Extensions

Block literal expressions within functions are extended to allow const
use of C++ objects, pointers, or references held in automatic storage.

As usual, within the block, references to captured variables become
const-qualified, as if they were references to members of a const
object. Note that this does not change the type of a variable of
reference type.

For example, given a class Foo:

```c
Foo foo;
Foo &fooRef = foo;
Foo *fooPtr = &foo;
```

A Block that referenced these variables would import the variables as
const variations:

```c
const Foo block_foo = foo;
Foo &block_fooRef = fooRef;
Foo *const block_fooPtr = fooPtr;
```

Captured variables are copied into the Block at the instant of
evaluating the Block literal expression. They are also copied when
calling `Block_copy()` on a Block allocated on the stack. In both
cases, they are copied as if the variable were const-qualified, and
it's an error if there's no such constructor.

Captured variables in Blocks on the stack are destroyed when control
leaves the compound statement that contains the Block literal
expression. Captured variables in Blocks on the heap are destroyed
when the reference count of the Block drops to zero.

Variables declared as residing in `__block` storage may be initially
allocated in the heap or may first appear on the stack and be copied
to the heap as a result of a `Block_copy()` operation. When copied
from the stack, `__block` variables are copied using their normal
qualification (i.e. without adding const). In C++11, `__block`
variables are copied as x-values if that is possible, then as l-values
if not; if both fail, it's an error. The destructor for any initial
stack-based version is called at the variable's normal end of scope.

References to `this`, as well as references to non-static members of
any enclosing class, are evaluated by capturing `this` just like a
normal variable of C pointer type.

Member variables that are Blocks may not be overloaded by the types of
their arguments.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/BlockLanguageSpec.html. Licence: Apache-2.0 with LLVM exceptions.

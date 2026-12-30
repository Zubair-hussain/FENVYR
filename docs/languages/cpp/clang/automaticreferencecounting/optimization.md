# AutomaticReferenceCounting: Optimization

Within this section, the word `function` will be used to
refer to any structured unit of code, be it a C function, an
Objective-C method, or a block.

This specification describes ARC as performing specific `retain` and
`release` operations on retainable object pointers at specific
points during the execution of a program. These operations make up a
non-contiguous subsequence of the computation history of the program.
The portion of this sequence for a particular retainable object
pointer for which a specific function execution is directly
responsible is the `formal local retain history` of the
object pointer. The corresponding actual sequence executed is the
`dynamic local retain history`.

However, under certain circumstances, ARC is permitted to re-order and
eliminate operations in a manner which may alter the overall
computation history beyond what is permitted by the general "as if"
rule of C/C++ and the `restrictions` on
the implementation of `retain` and `release`.

ARC makes no guarantees about the execution of a computation history
which contains undefined behavior. In particular, ARC makes no
guarantees in the presence of race conditions.

ARC may assume that any retainable object pointers it receives or
generates are instantaneously valid from that point until a point
which, by the concurrency model of the host language, happens-after
the generation of the pointer and happens-before a release of that
object (possibly via an aliasing pointer or indirectly due to
destruction of a different object).

ARC may assume that non-ARC code engages in sensible balancing
behavior and does not rely on exact or minimum retain count values
except as guaranteed by `__strong` object invariants or +1 transfer
conventions. For example, if an object is provably double-retained
and double-released, ARC may eliminate the inner retain and release;
it does not need to guard against code which performs an unbalanced
release followed by a "balancing" retain.

### Object liveness

ARC may not allow a retainable object `X` to be deallocated at a
time `T` in a computation history if:

- `X` is the value stored in a `__strong` object `S` with
  `precise lifetime semantics`, or
- `X` is the value stored in a `__strong` object `S` with
  imprecise lifetime semantics and, at some point after `T` but
  before the next store to `S`, the computation history features a
  load from `S` and in some way depends on the value loaded, or
- `X` is a value described as being released at the end of the
  current full-expression and, at some point after `T` but before
  the end of the full-expression, the computation history depends
  on that value.

A computation history depends on a pointer value `P` if it:

- performs a pointer comparison with `P`,
- loads from `P`,
- stores to `P`,
- depends on a pointer value `Q` derived via pointer arithmetic
  from `P` (including an instance-variable or field access), or
- depends on a pointer value `Q` loaded from `P`.

Dependency applies only to values derived directly or indirectly from
a particular expression result and does not occur merely because a
separate pointer value dynamically aliases `P`. Furthermore, this
dependency is not carried by values that are stored to objects.

### No object lifetime extension

If, in the formal computation history of the program, an object `X`
has been deallocated by the time of an observable side-effect, then
ARC must cause `X` to be deallocated by no later than the occurrence
of that side-effect, except as influenced by the re-ordering of the
destruction of objects.

### Precise lifetime semantics

In general, ARC maintains an invariant that a retainable object pointer held in
a `__strong` object will be retained for the full formal lifetime of the
object. Objects subject to this invariant have `precise lifetime
semantics`.

By default, local variables of automatic storage duration do not have precise
lifetime semantics. Such objects are simply strong references which hold
values of retainable object pointer type, and these values are still fully
subject to the optimizations on values under local control.

A local variable of retainable object owner type and automatic storage duration
may be annotated with the `objc_precise_lifetime` attribute to indicate that
it should be considered to be an object with precise lifetime semantics.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.

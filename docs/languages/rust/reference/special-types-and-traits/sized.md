# Special types and traits: Sized

The [`Sized`] trait indicates that the size of this type is known at compile-time; that is, it's not a [dynamically sized type].

[Type parameters] (except `Self` in traits) are `Sized` by default, as are [associated types].

`Sized` is always implemented automatically by the compiler, not by [implementation items].

These implicit `Sized` bounds may be relaxed by using the special `?Sized` bound.

[`Arc<Self>`]: std::sync::Arc
[`Deref`]: std::ops::Deref
[`DerefMut`]: std::ops::DerefMut
[`MaybeUninit<T>`]: core::mem::MaybeUninit
[`Pin<P>`]: std::pin::Pin
[`Rc<Self>`]: std::rc::Rc
[`RefUnwindSafe`]: std::panic::RefUnwindSafe
[`Termination`]: std::process::Termination
[`UnwindSafe`]: std::panic::UnwindSafe
[`Unpin`]: std::marker::Unpin

[1-aligned]: layout.properties.align
[ABI]: glossary.abi
[alignment]: layout.properties.align
[Arrays]: types/array.md
[associated types]: items/associated-items.md#associated-types
[call expressions]: expressions/call-expr.md
[C-variadic functions]: items.fn.c-variadic
[deref coercions]: type-coercions.md#coercion-types
[dereference operator]: expressions/operator-expr.md#the-dereference-operator
[destructor]: destructors.md
[drop check]: ../nomicon/dropck.html
[dynamically sized type]: dynamically-sized-types.md
[Function pointers]: types/function-pointer.md
[Function items]: types/function-item.md
[implementation items]: items/implementations.md
[indexing expressions]: expressions/array-expr.md#array-and-slice-indexing-expressions
[interior mutability]: interior-mutability.md
[main function]: crates-and-source-files.md#main-functions
[Methods]: items/associated-items.md#associated-functions-and-methods
[method resolution]: expressions/method-call-expr.md
[moved from]: expr.move.movable-place
[operators]: expressions/operator-expr.md
[orphan rules]: items/implementations.md#trait-implementation-coherence
[size]: layout.properties.size
[`static` items]: items/static-items.md
[test functions]: attributes/testing.md#the-test-attribute
[the standard library]: std
[trait object]: types/trait-object.md
[Tuples]: types/tuple.md
[Type parameters]: types/parameters.md
[valid]: undefined.validity
[`VaList`]: core::ffi::VaList
[variance]: subtyping.md#variance
[zero-sized]: glossary.zst
[Closures]: types/closure.md

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.

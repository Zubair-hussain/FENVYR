# Import Attributes: Optimizations by Comparing Non-Normalized Intersections

In TypeScript, unions and intersections always follow a specific form, where intersections can't contain union types.
That means that when we create an intersection over a union like `A & (B | C)`, that intersection will be normalized into `(A & B) | (A & C)`.
Still, in some cases the type system will maintain the original form for display purposes.

It turns out that the original form can be used for some clever fast-path comparisons between types.

For example, let's say we have `SomeType & (Type1 | Type2 | ... | Type99999NINE)` and we want to see if that's assignable to `SomeType`.
Recall that we don't really have an intersection as our source type &mdash; we have a union that looks like `(SomeType & Type1) | (SomeType & Type2) | ... |(SomeType & Type99999NINE)`.
When checking if a union is assignable to some target type, we have to check if *every* member of the union is assignable to the target type, and that can be very slow.

In TypeScript 5.3, we peek at the original intersection form that we were able to tuck away.
When we compare the types, we do a quick check to see if the target exists in any constituent of the source intersection.

For more information, [see this pull request](https://github.com/microsoft/TypeScript/pull/55851).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.

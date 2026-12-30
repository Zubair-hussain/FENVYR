# `using` Declarations and Explicit Resource Management: Named and Anonymous Tuple Elements

Tuple types have supported optional labels or names for each element.

```ts
type Pair<T> = [first: T, second: T];
```

These labels don't change what you're allowed to do with them — they're solely to help with readability and tooling.

However, TypeScript previously had a rule that tuples could not mix and match between labeled and unlabeled elements.
In other words, either no element could have a label in a tuple, or all elements needed one.

```ts
// ✅ fine - no labels
type Pair1<T> = [T, T];

// ✅ fine - all fully labeled
type Pair2<T> = [first: T, second: T];

// ❌ previously an error
type Pair3<T> = [first: T, T];
//                         ~
// Tuple members must all have names
// or all not have names.
```

This could be annoying for rest elements where we'd be forced to just add a label like `rest` or `tail`.

```ts
// ❌ previously an error
type TwoOrMore_A<T> = [first: T, second: T, ...T[]];
//                                          ~~~~~~
// Tuple members must all have names
// or all not have names.

// ✅
type TwoOrMore_B<T> = [first: T, second: T, rest: ...T[]];
```

It also meant that this restriction had to be enforced internally in the type system, meaning TypeScript would lose labels.

```ts
type HasLabels = [a: string, b: string];
type HasNoLabels = [number, number];
type Merged = [...HasNoLabels, ...HasLabels];
//   ^ [number, number, string, string]
//
//     'a' and 'b' were lost in 'Merged'
```

In TypeScript 5.2, the all-or-nothing restriction on tuple labels has been lifted.
The language can now also preserve labels when spreading into an unlabeled tuple.

We'd like to extend our thanks to [Josh Goldberg](https://github.com/JoshuaKGoldberg) and [Mateusz Burzyński](https://github.com/Andarist) who [collaborated to lift this restriction](https://github.com/microsoft/TypeScript/pull/53356).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.2.html. Licence: CC BY 4.0, code MIT.

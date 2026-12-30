# Union types: const enum (completely inlined enums)

Enums are very useful, but some programs don't actually need the generated code and would benefit from simply inlining all instances of enum members with their numeric equivalents. The new `const enum` declaration works just like a regular `enum` for type safety, but erases completely at compile time.

```ts
const enum Suit {
  Clubs,
  Diamonds,
  Hearts,
  Spades
}
var d = Suit.Diamonds;
```

Compiles to exactly:

```js
var d = 1;
```

TypeScript will also now compute enum values when possible:

```ts
enum MyFlags {
  None = 0,
  Neat = 1,
  Cool = 2,
  Awesome = 4,
  Best = Neat | Cool | Awesome
}
var b = MyFlags.Best; // emits var b = 7;
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.4.html. Licence: CC BY 4.0, code MIT.

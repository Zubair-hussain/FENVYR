# Introduction

Some of the unique concepts in TypeScript describe the shape of JavaScript objects at the type level.
One example that is especially unique to TypeScript is the concept of 'declaration merging'.
Understanding this concept will give you an advantage when working with existing JavaScript.
It also opens the door to more advanced abstraction concepts.

For the purposes of this article, "declaration merging" means that the compiler merges two separate declarations declared with the same name into a single definition.
This merged definition has the features of both of the original declarations.
Any number of declarations can be merged; it's not limited to just two declarations.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Declaration Merging.html. Licence: CC BY 4.0, code MIT.

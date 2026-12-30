# Declaration File Theory: A Deep Dive: Key Concepts

You can fully understand how to make any shape of declaration
by understanding some key concepts of how TypeScript works.

### Types

If you're reading this guide, you probably already roughly know what a type in TypeScript is.
To be more explicit, though, a _type_ is introduced with:

- A type alias declaration (`type sn = number | string;`)
- An interface declaration (`interface I { x: number[]; }`)
- A class declaration (`class C { }`)
- An enum declaration (`enum E { A, B, C }`)
- An `import` declaration which refers to a type

Each of these declaration forms creates a new type name.

### Values

As with types, you probably already understand what a value is.
Values are runtime names that we can reference in expressions.
For example `let x = 5;` creates a value called `x`.

Again, being explicit, the following things create values:

- `let`, `const`, and `var` declarations
- A `namespace` or `module` declaration which contains a value
- An `enum` declaration
- A `class` declaration
- An `import` declaration which refers to a value
- A `function` declaration

### Namespaces

Types can exist in _namespaces_.
For example, if we have the declaration `let x: A.B.C`,
we say that the type `C` comes from the `A.B` namespace.

This distinction is subtle and important -- here, `A.B` is not necessarily a type or a value.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Deep Dive.html. Licence: CC BY 4.0, code MIT.

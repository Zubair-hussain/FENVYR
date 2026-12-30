# Declaration File Theory: A Deep Dive: Simple Combinations: One name, multiple meanings

Given a name `A`, we might find up to three different meanings for `A`: a type, a value or a namespace.
How the name is interpreted depends on the context in which it is used.
For example, in the declaration `let m: A.A = A;`,
`A` is used first as a namespace, then as a type name, then as a value.
These meanings might end up referring to entirely different declarations!

This may seem confusing, but it's actually very convenient as long as we don't excessively overload things.
Let's look at some useful aspects of this combining behavior.

### Built-in Combinations

Astute readers will notice that, for example, `class` appeared in both the _type_ and _value_ lists.
The declaration `class C { }` creates two things:
a _type_ `C` which refers to the instance shape of the class,
and a _value_ `C` which refers to the constructor function of the class.
Enum declarations behave similarly.

### User Combinations

Let's say we wrote a module file `foo.d.ts`:

```ts
export var SomeVar: { a: SomeType };
export interface SomeType {
  count: number;
}
```

Then consumed it:

```ts
import * as foo from "./foo";
let x: foo.SomeType = foo.SomeVar.a;
console.log(x.count);
```

This works well enough, but we might imagine that `SomeType` and `SomeVar` were very closely related
such that you'd like them to have the same name.
We can use combining to present these two different objects (the value and the type) under the same name `Bar`:

```ts
export var Bar: { a: Bar };
export interface Bar {
  count: number;
}
```

This presents a very good opportunity for destructuring in the consuming code:

```ts
import { Bar } from "./foo";
let x: Bar = Bar.a;
console.log(x.count);
```

Again, we've used `Bar` as both a type and a value here.
Note that we didn't have to declare the `Bar` value as being of the `Bar` type -- they're independent.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Deep Dive.html. Licence: CC BY 4.0, code MIT.

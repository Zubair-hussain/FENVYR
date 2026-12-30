# Decorators: All enums Are Union enums

When TypeScript originally introduced enums, they were nothing more than a set of numeric constants with the same type.

```ts
enum E {
    Foo = 10,
    Bar = 20,
}
```

The only thing special about `E.Foo` and `E.Bar` was that they were assignable to anything expecting the type `E`.
Other than that, they were pretty much just `number`s.

```ts
function takeValue(e: E) {}

takeValue(E.Foo); // works
takeValue(123); // error!
```

It wasn't until TypeScript 2.0 introduced enum literal types that enums got a bit more special.
Enum literal types gave each enum member its own type, and turned the enum itself into a *union* of each member type.
They also allowed us to refer to only a subset of the types of an enum, and to narrow away those types.

```ts
// Color is like a union of Red | Orange | Yellow | Green | Blue | Violet
enum Color {
    Red, Orange, Yellow, Green, Blue, /* Indigo, */ Violet
}

// Each enum member has its own type that we can refer to!
type PrimaryColor = Color.Red | Color.Green | Color.Blue;

function isPrimaryColor(c: Color): c is PrimaryColor {
    // Narrowing literal types can catch bugs.
    // TypeScript will error here because
    // we'll end up comparing 'Color.Red' to 'Color.Green'.
    // We meant to use ||, but accidentally wrote &&.
    return c === Color.Red && c === Color.Green && c === Color.Blue;
}
```

One issue with giving each enum member its own type was that those types were in some part associated with the actual value of the member.
In some cases it's not possible to compute that value - for instance, an enum member could be initialized by a function call.

```ts
enum E {
    Blah = Math.random()
}
```

Whenever TypeScript ran into these issues, it would quietly back out and use the old enum strategy.
That meant giving up all the advantages of unions and literal types.

TypeScript 5.0 manages to make all enums into union enums by creating a unique type for each computed member.
That means that all enums can now be narrowed and have their members referenced as types as well.

For more details on this change, you can [read the specifics on GitHub](https://github.com/microsoft/TypeScript/pull/50528).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.0.html. Licence: CC BY 4.0, code MIT.

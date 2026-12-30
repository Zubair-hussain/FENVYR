# Enums: Enums at runtime

Enums are real objects that exist at runtime.
For example, the following enum

```ts
enum E {
  X,
  Y,
  Z,
}
```

can actually be passed around to functions

```ts
enum E {
  X,
  Y,
  Z,
}

function f(obj: { X: number }) {
  return obj.X;
}

// Works, since 'E' has a property named 'X' which is a number.
f(E);
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Enums.html. Licence: CC BY 4.0, code MIT.

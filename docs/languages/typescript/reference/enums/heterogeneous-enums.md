# Enums: Heterogeneous enums

Technically enums can be mixed with string and numeric members, but it's not clear why you would ever want to do so:

```ts
enum BooleanLikeHeterogeneousEnum {
  No = 0,
  Yes = "YES",
}
```

Unless you're really trying to take advantage of JavaScript's runtime behavior in a clever way, it's advised that you don't do this.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Enums.html. Licence: CC BY 4.0, code MIT.

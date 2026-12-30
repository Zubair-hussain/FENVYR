# Type Compatibility: Enums

Enums are compatible with numbers, and numbers are compatible with enums. Enum values from different enum types are considered incompatible. For example,

```ts
enum Status {
  Ready,
  Waiting,
}
enum Color {
  Red,
  Blue,
  Green,
}

let status = Status.Ready;
status = Color.Green; // Error
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Type Compatibility.html. Licence: CC BY 4.0, code MIT.

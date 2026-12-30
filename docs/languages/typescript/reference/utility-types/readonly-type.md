# Utility Types: Readonly<Type>

<blockquote class=bg-reading>

Released:
[2.1](/docs/handbook/release-notes/typescript-2-1.html#partial-readonly-record-and-pick)

</blockquote>

Constructs a type with all properties of `Type` set to `readonly`, meaning the properties of the constructed type cannot be reassigned.

### Example

```ts
// @errors: 2540
interface Todo {
  title: string;
}

const todo: Readonly<Todo> = {
  title: "Delete inactive users",
};

todo.title = "Hello";
```

This utility is useful for representing assignment expressions that will fail at runtime (i.e. when attempting to reassign properties of a [frozen object](https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Object/freeze)).

### `Object.freeze`

```ts
function freeze<Type>(obj: Type): Readonly<Type>;
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Utility Types.html. Licence: CC BY 4.0, code MIT.

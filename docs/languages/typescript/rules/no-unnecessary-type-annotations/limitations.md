# no unnecessary type annotations: Limitations

TypeScript can tell a lint rule a variable's type, but not what that type would be without the annotation.
So this rule only reports an annotation when the code shows that the value's type can't depend on it, and misses some unnecessary annotations as a result.

It doesn't check:

- Function return types or class properties
- Parameters with default values in functions whose parameters might get types from how the function is used, such as callbacks
- Parameters of functions that aren't directly a variable's value or a call's argument, such as methods in an object literal

It also skips values whose type might be inferred from the annotation:

- Functions, object literals, array literals, and JSX
- Calls to generic functions or classes without explicit type arguments, such as `users.map(user => user.name)`
- Functions passed to a generic function from inside that same function
- Immediately invoked functions without a return type
- Destructuring patterns containing default values that are functions, object literals, or non-empty array literals, or that are for a union of an object type and other types, such as `Element | string`

### Circular Inference Across Files

This rule only looks for [circular inference](#circular-inference) within the file being linted.
It might report an annotation that's needed because another file's types depend on it, such as when two files import from each other.
Removing the annotation on `current` here would cause type errors, because the types of `current` and `getNext` would each depend on the other:

```ts
// a.ts

export const current: number = getNext();

// b.ts

export function getNext() {
  return current + 1;
}
```

### `isolatedDeclarations`

The [`isolatedDeclarations`](https://www.typescriptlang.org/tsconfig/#isolatedDeclarations) compiler option requires explicit types on exports.
When it's enabled, this rule doesn't check variables declared at the top level of a file or namespace, or parameters with default values unless their function is inside a block and isn't returned from it.

### `emitDecoratorMetadata`

The [`emitDecoratorMetadata`](https://www.typescriptlang.org/tsconfig/#emitDecoratorMetadata) compiler option emits the types that decorated functions' parameters are annotated with.
When it's enabled, this rule doesn't check those parameters' annotations if they have default values.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-annotations. Licence: MIT.

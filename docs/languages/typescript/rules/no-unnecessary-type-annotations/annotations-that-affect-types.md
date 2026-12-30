# no unnecessary type annotations: Annotations That Affect Types

Some annotations repeat the inferred type but still change how TypeScript checks other code.
This rule doesn't report them.

### Narrowing Through Conditions

TypeScript narrows types through a condition stored in a `const` only if the `const` has no annotation.
Removing this annotation would narrow `input` to `string` inside the `if`:

```ts
declare const input: string | number;

const isText: boolean = typeof input === 'string';

if (isText) {
  input; // string | number
}
```

### Assertion Functions

TypeScript requires [assertion functions](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-7.html#assertion-functions) to be called through names with explicit types.
Removing this annotation would cause a type error on `check(value)`:

```ts
type Assert = (value: unknown) => asserts value;

declare function createAssert(): Assert;

const check: Assert = createAssert();

declare const value: string | undefined;

check(value);
```

### Circular Inference

TypeScript can't infer a type that depends on itself.
Removing this annotation would cause type errors, because the types of `next` and `countDown` would each depend on the other:

```ts
function countDown(n: number) {
  const next: number = n > 0 ? countDown(n - 1) : 0;
  return next;
}
```

### Default Values Inside Destructuring

TypeScript adds the type of a default value inside a destructuring pattern to the type of its variable only if the pattern has no annotation.
Removing this annotation would change the type of `size` from `number` to `any`:

```ts
interface Options {
  size?: number;
}

declare const config: any;
declare const options: Options;

const { size = config.size }: Options = options;
```

### Other Meaningful Annotations

This rule also doesn't report these annotations, which say more than the type alone:

- Type aliases that TypeScript wouldn't show on its own, such as `UserId` in `const id: UserId = getId()` with `type UserId = string`
- Types that refer to another declaration, such as `typeof value`, `import('module').Type`, or `Config['port']`
- `any`, `never`, `null`, `undefined`, and `symbol`, which are often written on purpose, or inferred differently under other compiler options

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-annotations. Licence: MIT.

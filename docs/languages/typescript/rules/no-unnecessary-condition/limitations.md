# no unnecessary condition: Limitations

This rule is powered by TypeScript types, therefore, if the types do not match the runtime behavior, the rule may report inaccurately.
This can happen in several commonplace scenarios.

### Possibly-undefined indexed access

By default, TypeScript optimistically assumes that indexed access will always return a value.
This means that cases like the following will be erroneously flagged as unnecessary conditions:

```ts
const array: string[] = [];
const firstElement = array[0];
// false positive
if (firstElement != null) {
  // ...
}

const record: Record<string, string> = {};
const someValue = record.someKey;
// false positive
if (someValue != null) {
  // ...
}
```

To get pessimistic, but correct, types for these cases, you can use TypeScript's [`noUncheckedIndexedAccess` compiler option](https://www.typescriptlang.org/tsconfig/#noUncheckedIndexedAccess), though this is often unwieldy in real-world usage.
Another workaround is to use `array.at(0)` (which is always possibly-undefined) to indicate array access that may be out-of-bounds.
Otherwise, a disable comment will often make sense for these kinds of cases.

### Values modified within function calls

The following code will be erroneously flagged as unnecessary, even though the condition is modified within the function call.

```ts
let condition = false;

const f = () => {
  condition = Math.random() > 0.5;
};
f();

if (condition) {
  // ...
}
```

This occurs due to limitations of TypeScript's type narrowing.
See [microsoft/TypeScript#9998](https://github.com/microsoft/TypeScript/issues/9998) for details.
We recommend using a [type assertion](https://www.typescriptlang.org/docs/handbook/2/everyday-types.html#type-assertions) in these cases, like so:

```ts
let condition = false as boolean;

const f = () => {
  condition = Math.random() > 0.5;
};
f();

if (condition) {
  // ...
}
```

### Object types

typescript-eslint assumes that all [object types](https://www.typescriptlang.org/docs/handbook/2/objects.html) represent JavaScript objects, which are always truthy. This is not always the case, because object types only represent the shape of values.

```ts
function foo(x: { toString(): string }) {
  if (x) {
    // Unnecessary conditional, value is always truthy.
  }
}

foo(''); // Allowed by TypeScript; value is falsy
```

In this example, the type of `x` is an object type. However, JavaScript primitives like `string` and `number` also have the `toString` method and can be assigned to `x`, and these primitives can be falsy (e.g., `''` and `0`).

Using the `object` type does not solve this issue. Although primitives aren't directly assignable to the `object` type, they are assignable to object types, which are in turn assignable to the `object` type. This is an [intentionally unsound TypeScript behavior](https://github.com/microsoft/TypeScript/issues/60582) for compatibility and convenience.

```ts
function foo(x: object) {
  if (x) {
    // Unnecessary conditional, value is always truthy.
  }
}

const obj: { toString(): string } = ''; // Allowed by TypeScript; value is falsy
foo(obj);
```

This only happens if your object type is not sufficiently constrained; most object types contain properties that cannot be satisfied by primitives. When an error of this kind occurs, we recommend using a disable comment.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-condition. Licence: MIT.

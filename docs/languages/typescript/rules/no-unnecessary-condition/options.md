# no unnecessary condition: Options

### `allowConstantLoopConditions`

#### `'never'`

Disallow constant conditions in loops. Same as `false`.

Example of incorrect code for `{ allowConstantLoopConditions: 'never' }`:

```ts
while (true) {
  // ...
}

for (; true;) {
  // ...
}

do {
  // ...
} while (true);
```

#### `'always'`

Allow constant conditions in loops. Same as `true`.

Example of correct code for `{ allowConstantLoopConditions: 'always' }`:

```ts
while (true) {
  // ...
}

for (; true;) {
  // ...
}

do {
  // ...
} while (true);
```

#### `'only-allowed-literals'`

Permit idiomatic constant literal conditions in `while` loop conditions.

Specifically, `true`, `false`, `0`, and `1` are allowed despite always being truthy or falsy, as these are common patterns and are not likely to represent developer errors.

Example of correct code for `{ allowConstantLoopConditions: 'only-allowed-literals' }`:

```ts
while (true) {
  // ...
}
```

Example of incorrect code for `{ allowConstantLoopConditions: 'only-allowed-literals' }`:

```ts
// `alwaysTrue` has the type of `true` (which isn't allowed)
// as only the literal value of `true` is allowed.

declare const alwaysTrue: true;

while (alwaysTrue) {
  // ...
}

// not even a variable that references the value of `true` is allowed, only
// the literal value of `true` used directly.

const thisIsTrue = true;

while (thisIsTrue) {
  // ...
}
```

### `checkTypePredicates`

Example of additional incorrect code with `{ checkTypePredicates: true }`:

```ts
function assert(condition: unknown): asserts condition {
  if (!condition) {
    throw new Error('Condition is falsy');
  }
}

assert(false); // Unnecessary; condition is always falsy.

const neverNull = {};
assert(neverNull); // Unnecessary; condition is always truthy.

function isString(value: unknown): value is string {
  return typeof value === 'string';
}

declare const s: string;
declare const n: number;

// Unnecessary; s is always a string.
if (isString(s)) {
}

// Unnecessary; n can never be a string.
if (isString(n)) {
}

function assertIsString(value: unknown): asserts value is string {
  if (!isString(value)) {
    throw new Error('Value is not a string');
  }
}

assertIsString(s); // Unnecessary; s is always a string.
assertIsString(n); // Unnecessary; n can never be a string.
```

Whether this option makes sense for your project may vary.
Some projects may intentionally use type predicates to ensure that runtime values do indeed match the types according to TypeScript, especially in test code.
Often, it makes sense to use eslint-disable comments in these cases, with a comment indicating why the condition should be checked at runtime, despite appearing unnecessary.
However, in some contexts, it may be more appropriate to keep this option disabled entirely.

This option assumes that type predicates accurately describe their runtime behavior, according to TypeScript's semantics.

For a type predicate such as `isString(value): value is string`, TypeScript's control-flow analysis assumes that the function returns `true` _if and only if_ `value` has the type `string`. If a predicate performs additional runtime checks that are not represented in its return type, this option may report conditions that are still meaningful at runtime.

Similarly, this option also assumes that a well-formed assertion function follows the same if-and-only-if semantics as a type predicate. For example, given `assertIsString(value): asserts value is string`, it is assumed both that the function will throw if `value` is not a string, and that it will _not_ throw if `value` is _any_ string. Some assertion function typings in the wild, such as Node's `assert.strictEqual()`, do not follow the second assumption (see more discussion at [TypeScript#63635](https://github.com/microsoft/TypeScript/issues/63635)). In those cases, this option may report a runtime-meaningful assertion as unnecessary, so you may need to disable the option or suppress the report.

### `allowRuleToRunWithoutStrictNullChecksIKnowWhatIAmDoing`

This option will be removed in the next major version of typescript-eslint.

If this is set to `false`, then the rule will error on every file whose `tsconfig.json` does _not_ have the `strictNullChecks` compiler option (or `strict`) set to `true`.

Without `strictNullChecks`, TypeScript essentially erases `undefined` and `null` from the types. This means when this rule inspects the types from a variable, **it will not be able to tell that the variable might be `null` or `undefined`**, which essentially makes this rule useless.

You should be using `strictNullChecks` to ensure complete type-safety in your codebase.

If for some reason you cannot turn on `strictNullChecks`, but still want to use this rule - you can use this option to allow it - but know that the behavior of this rule is _undefined_ with the compiler option turned off. We will not accept bug reports if you are using this option.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-condition. Licence: MIT.

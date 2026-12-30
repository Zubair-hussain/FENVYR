# prefer optional chain: Options

In the context of the descriptions below a "loose boolean" operand is any operand that implicitly coerces the value to a boolean.
Specifically the argument of the not operator (`!loose`) or a bare value in a logical expression (`loose && looser`).

### `allowPotentiallyUnsafeFixesThatModifyTheReturnTypeIKnowWhatImDoing`

When this option is `true`, the rule will provide an auto-fixer for cases where the return type of the expression would change. For example for the expression `!foo || foo.bar` the return type of the expression is `true | T`, however for the equivalent optional chain `foo?.bar` the return type of the expression is `undefined | T`. Thus changing the code from a logical expression to an optional chain expression has altered the type of the expression.

In some cases this distinction _may_ matter - which is why these fixers are considered unsafe - they may break the build! For example in the following code:

```ts
declare const foo: { bar: boolean } | null | undefined;
declare function acceptsBoolean(arg: boolean): void;

// ✅ typechecks successfully as the expression only returns `boolean`
acceptsBoolean(foo != null && foo.bar);

// ❌ typechecks UNSUCCESSFULLY as the expression returns `boolean | undefined`
acceptsBoolean(foo?.bar);
```

This style of code isn't super common - which means having this option set to `true` _should_ be safe in most codebases. However we default it to `false` due to its unsafe nature. We have provided this option for convenience because it increases the autofix cases covered by the rule. If you set option to `true` the onus is entirely on you and your team to ensure that each fix is correct and safe and that it does not break the build.

When this option is `false` unsafe cases will have suggestion fixers provided instead of auto-fixers - meaning you can manually apply the fix using your IDE tooling.

### `checkAny`

Examples of code for this rule with `{ checkAny: true }`:

```ts
declare const thing: any;

thing && thing.toString();
```

```ts
declare const thing: any;

thing?.toString();
```

### `checkUnknown`

Examples of code for this rule with `{ checkUnknown: true }`:

```ts
declare const thing: unknown;

thing && thing.toString();
```

```ts
declare const thing: unknown;

thing?.toString();
```

### `checkString`

Examples of code for this rule with `{ checkString: true }`:

```ts
declare const thing: string;

thing && thing.toString();
```

```ts
declare const thing: string;

thing?.toString();
```

### `checkNumber`

Examples of code for this rule with `{ checkNumber: true }`:

```ts
declare const thing: number;

thing && thing.toString();
```

```ts
declare const thing: number;

thing?.toString();
```

### `checkBoolean`

This rule intentionally ignores the following case:

```ts
declare const x: false | { a: string };
x && x.a;
!x || x.a;
```

The boolean expression narrows out the non-nullish falsy cases - so converting the chain to `x?.a` would introduce a type error.

Examples of code for this rule with `{ checkBoolean: true }`:

```ts
declare const thing: true;

thing && thing.toString();
```

```ts
declare const thing: true;

thing?.toString();
```

### `checkBigInt`

Examples of code for this rule with `{ checkBigInt: true }`:

```ts
declare const thing: bigint;

thing && thing.toString();
```

```ts
declare const thing: bigint;

thing?.toString();
```

### `checkIfStatements`

When this option is `true`, an `if` statement is treated the same as an `&&` between its condition and its body.
It's only reported if it has no `else` and its whole condition and body make up a single chain.

Examples of code for this rule with `{ checkIfStatements: true }`:

```ts
declare const callback: (() => void) | undefined;

if (callback) {
  callback();
}
```

```ts
declare const callback: (() => void) | undefined;

callback?.();
```

### `requireNullish`

Examples of code for this rule with `{ requireNullish: true }`:

```ts
declare const thing1: string | null;
thing1 && thing1.toString();
```

```ts
declare const thing1: string | null;
thing1?.toString();

declare const thing2: string;
thing2 && thing2.toString();
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/prefer-optional-chain. Licence: MIT.

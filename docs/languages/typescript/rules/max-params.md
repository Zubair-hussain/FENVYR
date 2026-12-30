# max params

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/max-params/** for documentation.

It adds support for TypeScript `this` parameters so they won't be counted as a parameter.

## Options

This rule adds the following options:

```ts
interface Options extends BaseMaxParamsOptions {
  countVoidThis?: boolean;
}

const defaultOptions: Options = {
  ...baseMaxParamsOptions,
  countVoidThis: false,
};
```

### `countVoidThis`

Example of a code when `countVoidThis` is set to `false` and `max` is `1`:

```ts
function hasNoThis(this: void, first: string, second: string) {
  // ...
}
```

```ts
function hasNoThis(this: void, first: string) {
  // ...
}
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/max-params. Licence: MIT.

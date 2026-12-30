# strict void return: Options

### `allowReturnAny`

Additional incorrect code when the option is **disabled**:

```ts
declare function fn(cb: () => void): void;

fn(() => JSON.parse('{}'));

fn(() => {
  return someUntypedApi();
});
```

```ts
declare function fn(cb: () => void): void;

fn(() => void JSON.parse('{}'));

fn(() => {
  someUntypedApi();
});
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/strict-void-return. Licence: MIT.

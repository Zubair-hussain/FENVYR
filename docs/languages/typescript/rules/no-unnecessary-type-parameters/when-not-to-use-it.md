# no unnecessary type parameters: When Not To Use It

This rule will report on functions that use type parameters solely to test types, for example:

```ts
function assertType<T>(arg: T) {}

assertType<number>(123);
assertType<number>('abc');
//                 ~~~~~
// Argument of type 'string' is not assignable to parameter of type 'number'.
```

If you're using this pattern then you'll want to disable this rule on files that test types.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-parameters. Licence: MIT.

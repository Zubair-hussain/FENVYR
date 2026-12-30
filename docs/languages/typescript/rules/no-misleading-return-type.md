# no misleading return type

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/no-misleading-return-type/** for documentation.

Explicit return type annotations can retain union constituents after the implementation no longer requires them.
Callers must then handle types that TypeScript does not infer for any returned expression.

This rule reports a union constituent in a return type when the function would still type-check without it.
Literal types satisfy their corresponding primitive types, so returning `'ready'` satisfies a `string` constituent.
A function that can reach the end of its body without returning a value needs `undefined` or `void`.

Besides the return type itself, the rule checks unions in these positions inside it:

- the type argument of the `Promise` that an async function returns
- an array or tuple element type
- the type of a `readonly` property of an object type
- a type argument of a class or an interface, such as `Promise`, `Set`, or `Map`

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-misleading-return-type. Licence: MIT.

# no array constructor

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/no-array-constructor/** for documentation.

It adds support for the generically typed `Array` constructor (`new Array<Foo>()`).

```ts
Array(0, 1, 2);
new Array(0, 1, 2);
```

```ts
Array<number>(0, 1, 2);
new Array<Foo>(x, y, z);

Array(500);
new Array(someOtherArray.length);
```

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-array-constructor. Licence: MIT.

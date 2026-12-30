# prefer optional chain

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/prefer-optional-chain/** for documentation.

`?.` optional chain expressions provide `undefined` if an object is `null` or `undefined`.
Because the optional chain operator _only_ chains when the property value is `null` or `undefined`, it is much safer than relying upon logical AND operator chaining `&&`; which chains on any _truthy_ value.
It is also often less code to use `?.` optional chaining than `&&` truthiness checks.

This rule reports on code where an `&&` operator, or a ternary with a `== null` or `!= null` check, can be safely replaced with `?.` optional chaining.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/prefer-optional-chain. Licence: MIT.

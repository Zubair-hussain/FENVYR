# no unnecessary type annotations

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/no-unnecessary-type-annotations/** for documentation.

TypeScript infers variable types from their initial values, and parameter types from their default values or how the function is used.
Annotating them with the type TypeScript would infer anyway adds code to read and keep up to date, without making any types stricter.

This rule checks for those unnecessary annotations.
It reports annotations when removing them wouldn't change any types or cause type errors.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-annotations. Licence: MIT.

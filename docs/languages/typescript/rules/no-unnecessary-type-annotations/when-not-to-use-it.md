# no unnecessary type annotations: When Not To Use It

If you prefer variables and parameters to have explicit types even when TypeScript can infer them, this rule may not be for you.

This rule conflicts with [`typedef`](./typedef.mdx) options that require annotations on variables or parameters.

[`no-inferrable-types`](./no-inferrable-types.mdx) overlaps with this rule for variables initialized to primitive values, and is planned to be deprecated in favor of this rule.
It also reports class properties, which this rule doesn't check.
But it reports `const count: number = 0`, which this rule allows because the annotation changes the type from `0` to `number`.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-type-annotations. Licence: MIT.

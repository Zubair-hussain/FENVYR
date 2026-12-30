# prefer readonly parameter types: When Not To Use It

If your project does not attempt to enforce strong immutability guarantees of parameters, you can avoid this rule.

This rule is very strict on what it considers mutable.
Many types that describe themselves as readonly are considered mutable because they have mutable properties such as arrays or tuples.
To work around these limitations, you might need to use the rule's options.
In particular, the [`allow` option](#allow) can explicitly mark a type as readonly.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/prefer-readonly-parameter-types. Licence: MIT.

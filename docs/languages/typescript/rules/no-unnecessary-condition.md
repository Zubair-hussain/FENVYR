# no unnecessary condition

> 🛑 This file is source code, not the primary documentation location! 🛑
>
> See **https://typescript-eslint.io/rules/no-unnecessary-condition/** for documentation.

Any expression being used as a condition must be able to evaluate as truthy or falsy in order to be considered "necessary".
Conversely, any expression that always evaluates to truthy or always evaluates to falsy, as determined by the type of the expression, is considered unnecessary and will be flagged by this rule.
The rule also flags `??`, `||` and `&&` when the right-hand side is a literal or `undefined` and is the only value the left-hand side can have whenever the right-hand side would be used, such as `value ?? undefined` when `value` is `string | undefined`.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-unnecessary-condition. Licence: MIT.

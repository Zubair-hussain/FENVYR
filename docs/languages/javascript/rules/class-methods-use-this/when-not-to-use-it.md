# class-methods-use-this: When Not To Use It

Fixing violations of this rule almost always is a breaking change, since it requires a change at every usage of the affected method.
Therefore, if your project has downstream consumers you cannot break, or you do not wish to make invasive changes to every call site of a method, it likely does not make sense to address violations of this rule.

---
Source: ESLint, https://eslint.org/docs/latest/rules/class-methods-use-this. Licence: MIT.

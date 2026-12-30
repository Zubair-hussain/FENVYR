# no misleading return type: When Not To Use It

An API may intentionally declare values that its current implementation does not return, such as for forward compatibility.
A function may also return an array, a `Set`, or a `Map` that its callers later add values of other types to.
If those conventions are common in your project, you might not want to use this rule.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-misleading-return-type. Licence: MIT.

# eval(): Syntax

```js
eval(script)
```

### Parameters

- `script`
  - : A `TrustedScript` instance or string representing a JavaScript expression, statement, or sequence of statements. The expression can include variables and properties of existing objects. It will be parsed as a script, so [`import`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import) declarations (which can only exist in modules) are not allowed.

### Return value

The completion value of evaluating the given code. If the completion value is empty, `undefined` is returned. If `script` is not a `TrustedScript` or string primitive, `eval()` returns the argument unchanged.

### Exceptions

- `SyntaxError`
  - : The `script` parameter cannot be parsed as a script.
- `TypeError`
  - : `script` is a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.

The method also throws any exception that occurs during evaluation of the code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/eval. Licence: CC BY-SA 2.5, code examples CC0.

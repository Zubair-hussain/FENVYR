# preserve-caught-error

JavaScript developers often re-throw errors in `catch` blocks to add context but forget to preserve the original error, resulting in lost debugging information.

Using the `cause` option when throwing new errors helps retain the original error and maintain complete error chains, which improves debuggability and traceability.

```js
try {
	await fetch("https://xyz.com/resource");
} catch(error) {
	// Throw a more specific error without losing original context
	throw new Error("Failed to fetch resource", {
		cause: error
	});
}
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/preserve-caught-error. Licence: MIT.

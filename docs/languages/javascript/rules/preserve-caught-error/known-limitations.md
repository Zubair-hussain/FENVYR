# preserve-caught-error: Known Limitations

The `errorClassNames` option accepts names, not references to specific error classes. The rule matches these configured names in the AST and does not resolve scope or type information.

As a result, a local class can shadow the intended error class while having the same name. The rule cannot distinguish the local class from the intended class and may report a false positive.

For example:

```js
/* eslint preserve-caught-error: ["error", { errorClassNames: ["AppError"] }] */

function makeWrapped() {
	class AppError {
		constructor(err) {
			this.original = err;
		}
	}

	try {
		doSomething();
	} catch (err) {
		throw new AppError(err);
	}
}
```

Here, `AppError` is configured by name, but the local `AppError` class is different from the intended global/imported class. The rule still matches the name and may report a missing `cause`, even though this local class has a different constructor signature and does not accept an options object containing `cause`.

---
Source: ESLint, https://eslint.org/docs/latest/rules/preserve-caught-error. Licence: MIT.

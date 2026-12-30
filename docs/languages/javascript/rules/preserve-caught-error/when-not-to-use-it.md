# preserve-caught-error: When Not To Use It

You might not want to enable this rule if:

- You follow a custom error-handling approach where the original error is intentionally omitted from re-thrown errors (e.g., to avoid exposing internal details or to log the original error separately).

- You use a third-party or internal error-handling library that preserves error context using non-standard properties (e.g., [verror](https://www.npmjs.com/package/verror)) instead of the cause option.

- (In rare cases) you are targeting legacy environments where the cause option in `Error` constructors is not supported.

---
Source: ESLint, https://eslint.org/docs/latest/rules/preserve-caught-error. Licence: MIT.

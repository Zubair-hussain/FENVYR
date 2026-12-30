# Trusted Types API: Interfaces

- `TrustedHTML`
  - : Represents a string to insert into an injection sink that will render it as HTML.
- `TrustedScript`
  - : Represents a string to insert into an injection sink that could lead to the script being executed.
- `TrustedScriptURL`
  - : Represents a string to insert into an injection sink that will parse it as a URL of an external script resource.
- `TrustedTypePolicy`
  - : Defines the functions used to create the above Trusted Type objects.
- `TrustedTypePolicyFactory`
  - : Creates policies and verifies that Trusted Type object instances were created via one of the policies.

### Extensions to other interfaces

- `Window.trustedTypes`
  - : Returns the `TrustedTypePolicyFactory` object associated with the global object in the main thread.
    This is the entry point for using the API in the Window thread.
- `WorkerGlobalScope.trustedTypes`.
  - : Returns the `TrustedTypePolicyFactory` object associated with the global object in a worker.

### Extensions to HTTP

#### `Content-Security-Policy` directives

- `require-trusted-types-for`
  - : Enforces that Trusted Types are passed to DOM XSS [injection sinks](#concepts_and_usage).
- `trusted-types`
  - : Used to specify an allowlist of Trusted Types policy names.

#### `Content-Security-Policy` keywords

- [`trusted-types-eval`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy#trusted-types-eval)
  - : Allows [`eval()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/eval) and similar functions to be used but only when Trusted Types are supported and enforced.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Trusted_Types_API. Licence: CC BY-SA 2.5, code examples CC0.

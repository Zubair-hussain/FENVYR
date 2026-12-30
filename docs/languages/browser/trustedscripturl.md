# TrustedScriptURL

The **`TrustedScriptURL`** interface of the `Trusted Types API` represents a string that a developer can insert into an [injection sink](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage) that will parse it as a URL of an external script. These objects are created via `TrustedTypePolicy.createScriptURL()` and therefore have no constructor.

The value of a `TrustedScriptURL` object is set when the object is created and cannot be changed by JavaScript as there is no setter exposed.

## Instance methods

- `TrustedScriptURL.toJSON()`
  - : Returns a string representing the `TrustedScriptURL` object, which is the same value as `TrustedScriptURL.toString()`. Automatically called by `JSON.stringify()`.
- `TrustedScriptURL.toString()`
  - : A string containing the sanitized URL.

## Examples

The constant `sanitized` is an object created via a Trusted Types policy.

```js
const sanitized = scriptPolicy.createScriptURL(
  "https://example.com/my-script.js",
);
console.log(sanitized); /* a TrustedScriptURL object */
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/TrustedScriptURL. Licence: CC BY-SA 2.5, code examples CC0.

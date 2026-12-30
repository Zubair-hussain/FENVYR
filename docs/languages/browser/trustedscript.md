# TrustedScript

The **`TrustedScript`** interface of the `Trusted Types API` represents a string with an uncompiled script body that a developer can insert into an [injection sink](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage) that might execute the script. These objects are created via `TrustedTypePolicy.createScript()` and therefore have no constructor.

The value of a **TrustedScript** object is set when the object is created and cannot be changed by JavaScript as there is no setter exposed.

## Instance methods

- `TrustedScript.toJSON()`
  - : Returns a string representing the `TrustedScript` object, which is the same value as `TrustedScript.toString()`. Automatically called by `JSON.stringify()`.
- `TrustedScript.toString()`
  - : A string containing the sanitized script.

## Examples

The constant `sanitized` is an object created via a Trusted Types policy.

```js
const sanitized = scriptPolicy.createScript("eval('2 + 2')");
console.log(sanitized); /* a TrustedScript object */
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/TrustedScript. Licence: CC BY-SA 2.5, code examples CC0.

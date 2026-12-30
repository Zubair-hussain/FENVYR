# Navigator: buildID property

> This is not standard.

The **`buildID`** read-only property of the `Navigator` interface returns the build identifier of the browser. In modern browsers this property now returns a fixed timestamp as a privacy measure, e.g., `20181001000000` in Firefox 64 onwards.

## Value

A string representing the build identifier of the application. The build ID is in the form `YYYYMMDDHHMMSS`.

## Examples

```js
console.log(navigator.buildID);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/buildID. Licence: CC BY-SA 2.5, code examples CC0.

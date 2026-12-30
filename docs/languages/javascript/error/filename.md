# Error: fileName

> This is not standard.

The **`fileName`** data property of an `Error` instance contains the path to the file that raised this error.

## Value

A string.

## Description

This non-standard property contains the path to the file that raised this error. If called from a debugger context, the Firefox Developer Tools for example, "debugger eval code" is returned.

## Examples

### Using fileName

```js
const e = new Error("Could not parse input");
throw e;
// e.fileName could look like "file:///C:/example.html"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Error/fileName. Licence: CC BY-SA 2.5, code examples CC0.

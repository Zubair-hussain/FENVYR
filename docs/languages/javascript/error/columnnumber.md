# Error: columnNumber

> This is not standard.

The **`columnNumber`** data property of an `Error` instance contains the column number in the line of the file that raised this error.

## Value

A positive integer.

## Examples

### Using columnNumber

```js
try {
  throw new Error("Could not parse input");
} catch (err) {
  console.log(err.columnNumber); // 9
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Error/columnNumber. Licence: CC BY-SA 2.5, code examples CC0.

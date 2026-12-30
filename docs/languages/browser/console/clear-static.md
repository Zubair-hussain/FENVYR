# console: clear() static method

The **`console.clear()`** static method clears the console if possible.

A graphical console, like those in web browsers, will remove all previous messages; a console displaying on a terminal, like the one in Node.js, will attempt to clear it using an escape code or system API; otherwise the method will have no effect (and no error).

## Syntax

```js
console.clear()
```

### Parameters

None.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/console/clear_static. Licence: CC BY-SA 2.5, code examples CC0.

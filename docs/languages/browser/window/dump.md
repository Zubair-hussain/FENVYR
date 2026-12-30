# Window: dump() method

> This is not standard.

The **`Window.dump()`** method logs messages to the browser's standard output (`stdout`). If the browser was started from a terminal, output sent to `dump()` will appear in the terminal.

Output from `dump()` is _not_ sent to the browser's developer tools console. To log to the developer tools console, use [`console.log()`](https://developer.mozilla.org/en-US/docs/Web/API/console/log_static).

## Syntax

```js
dump(message)
```

### Parameters

- `message`
  - : A string containing the message to log.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/dump. Licence: CC BY-SA 2.5, code examples CC0.

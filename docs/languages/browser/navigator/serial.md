# Navigator: serial property

The **`serial`** read-only property of the `Navigator` interface returns a `Serial` object, which represents the entry point into the [Web Serial API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Serial_API).

The same instance of the `Serial` object will always be returned.

## Value

A `Serial` object.

## Examples

### List available ports

The following example uses the `getPorts()` method to initialize a list of available ports.

```js
navigator.serial.getPorts().then((ports) => {
  // Initialize the list of available ports with `ports` on page load.
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/serial. Licence: CC BY-SA 2.5, code examples CC0.

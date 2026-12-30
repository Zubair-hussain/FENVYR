# KeyboardEvent: metaKey property

The **`KeyboardEvent.metaKey`** read-only property returning a
boolean value that indicates if the <kbd>Meta</kbd> key was pressed
(`true`) or not (`false`) when the event occurred. Some operating
systems may intercept the key so it is never detected.

> [!NOTE]
> On Macintosh keyboards, this is the <kbd>⌘ Command</kbd> key.

> [!NOTE]
> Before Firefox 118, the <kbd>⊞ Windows</kbd> key was handled
> as an "OS" key rather than the "Meta" key. `KeyboardEvent.metaKey` was
> `false` when the <kbd>⊞ Windows</kbd> key was pressed.

When the <kbd>Meta</kbd> key itself is pressed or released, this property is `true` for its `keydown` event and `false` for its `keyup` event, because both events fire _after_ the state change.

## Value

A boolean value.

## Examples

```html
<button>Click me with the meta key</button>

<p id="output"></p>
```

```js
document.querySelector("button").addEventListener("click", (e) => {
  document.querySelector("#output").textContent =
    `metaKey pressed? ${e.metaKey}`;
});
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/metaKey. Licence: CC BY-SA 2.5, code examples CC0.

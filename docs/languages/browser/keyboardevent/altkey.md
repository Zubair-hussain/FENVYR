# KeyboardEvent: altKey property

The **`KeyboardEvent.altKey`** read-only property is a
boolean value that indicates if the <kbd>alt</kbd> key (<kbd>Option</kbd> or <kbd>⌥</kbd> on macOS) was pressed (`true`) or not (`false`) when
the event occurred.

When the <kbd>Alt</kbd> key itself is pressed or released, this property is `true` for its `keydown` event and `false` for its `keyup` event, because both events fire _after_ the state change.

## Value

A boolean value.

## Examples

```html
<p>
  Press any character key, with or without holding down the ALT key.<br />
  You can also use the SHIFT key together with the ALT key.
</p>
<pre id="output"></pre>
```

```js
const output = document.getElementById("output");

function showChar(e) {
  output.textContent = `Key KeyDown: "${e.key}"
ALT key KeyDown: ${e.altKey}
`;
}

document.addEventListener("keydown", showChar);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/altKey. Licence: CC BY-SA 2.5, code examples CC0.

# KeyboardEvent: key property: KeyboardEvent sequence

Every `KeyboardEvent` is fired in a pre-determined sequence. For a given key press, the sequence of `KeyboardEvent`s fired is as follows assuming that `Event.preventDefault` is not called:

1. A `keydown` event is first fired. If the key is held down further and the key produces a character key, then the event continues to be emitted in a platform implementation dependent interval and the `KeyboardEvent.repeat` read-only property is set to `true`.
2. If the key produces a character key that would result in a character being inserted into possibly an `<input>`, `<textarea>` or an element with `HTMLElement.contentEditable` set to true, the `beforeinput` and `input` event types are fired in that order. Note that some other implementations may fire `keypress` event if supported. The events will be fired repeatedly while the key is held down.
3. A `keyup` event is fired once the key is released. This completes the process.

In sequence 1 & 3, the `KeyboardEvent.key` attribute is defined and is set appropriately to a value according to the rules defined earlier.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/key. Licence: CC BY-SA 2.5, code examples CC0.

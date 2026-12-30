# Event: bubbles property

The **`bubbles`** read-only property of the `Event` interface indicates whether the event bubbles up through the DOM tree or not.

> [!NOTE]
> See [Event bubbling](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Scripting/Event_bubbling) for more information on bubbling.

## Value

A boolean value, which is `true` if the event bubbles up through the DOM tree.

## Example

```js
function handleInput(e) {
  // Check whether the event bubbles passes the event along
  if (!e.bubbles) {
    passItOn(e);
  }

  // Already bubbling
  doOutput(e);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Event/bubbles. Licence: CC BY-SA 2.5, code examples CC0.

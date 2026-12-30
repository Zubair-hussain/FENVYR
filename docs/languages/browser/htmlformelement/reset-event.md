# HTMLFormElement: reset event

The **`reset`** event fires when a `<form>` is reset.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("reset", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onreset = (event) => { }
```

## Event type

A generic `Event`.

## Examples

This example uses `EventTarget.addEventListener()` to listen for form resets, and logs the current `Event.timeStamp` whenever that occurs.

### HTML

```html
<form id="form">
  <label>Test checkbox: <input type="checkbox" /></label>
  <br /><br />
  <button type="reset">Reset form</button>
</form>
<p id="log"></p>
```

### JavaScript

```js
const form = document.getElementById("form");
const log = document.getElementById("log");

function logReset(event) {
  log.textContent = `Form reset! Timestamp: ${event.timeStamp}`;
}

form.addEventListener("reset", logReset);
```

### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/reset_event. Licence: CC BY-SA 2.5, code examples CC0.

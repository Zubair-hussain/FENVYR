# HTMLElement: command event

The **`command`** event of the `HTMLElement` interface fires on an element that is controlled via a `button` with valid `commandForElement` and `command` values, whenever the button is interacted with (e.g., it is clicked).

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("command", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
oncommand = (event) => { }
```

## Event type

A `CommandEvent`. Inherits from `Event`.

## Examples

### Basic example

```js
const popover = document.getElementById("mypopover");

// …

popover.addEventListener("command", (event) => {
  if (event.command === "show-popover") {
    console.log("Popover is about to be shown");
  }
});
```

### Event dispatch and cancellation

It is worth pointing out that `command` events fire on the element being invoked. If the button is clicked, it will first dispatch a `click` event which, if canceled, then the `command` event will not fire and the default behavior will not be run.
In addition to canceling the `click` event on the button, it is also possible to cancel the `command` event.

For example:

```js
button.addEventListener("click", (event) => {
  event.preventDefault(); // the `command` event will never fire
});
```

```js
element.addEventListener("command", (event) => {
  event.preventDefault(); // the `command` event fires but the default behavior is canceled
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/command_event. Licence: CC BY-SA 2.5, code examples CC0.

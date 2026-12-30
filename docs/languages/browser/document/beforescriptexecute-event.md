# Document: beforescriptexecute event

> This is not standard.

The `beforescriptexecute` event fires when a static `<script>` is about to start executing. It does not fire if the element is added dynamically, such as with `appendChild()`.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("beforescriptexecute", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onbeforescriptexecute = (event) => { }
```

## Event type

A generic `Event`.

## Examples

```js
function starting(e) {
  logMessage(`Starting script with ID: ${e.target.id}`);
}

document.addEventListener("beforescriptexecute", starting);
// Or (but note that this replaces other event listeners
// added using onbeforescriptexecute, if any)
document.onbeforescriptexecute = starting;
```

[View Live Example](https://mdn.dev/archives/media/samples/html/currentScript.html)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/beforescriptexecute_event. Licence: CC BY-SA 2.5, code examples CC0.

# Document: afterscriptexecute event

> This is not standard.

The `afterscriptexecute` event fires when a static `<script>` element finishes executing its script. It does not fire if the element is added dynamically, such as with `appendChild()`.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("afterscriptexecute", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onafterscriptexecute = (event) => { }
```

## Event type

A generic `Event`.

## Examples

```js
function finished(e) {
  logMessage(`Finished script with ID: ${e.target.id}`);
}

document.addEventListener("afterscriptexecute", finished);
// Or (but note that this replaces other event listeners
// added using onafterscriptexecute, if any)
document.onafterscriptexecute = finished;
```

[View Live Example](https://mdn.dev/archives/media/samples/html/currentScript.html)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/afterscriptexecute_event. Licence: CC BY-SA 2.5, code examples CC0.

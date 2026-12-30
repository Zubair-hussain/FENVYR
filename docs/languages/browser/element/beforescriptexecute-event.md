# Element: beforescriptexecute event

> This is not standard.

> [!WARNING]
> This event was a proposal in an early version of the specification. Do not rely on it.

The **`beforescriptexecute`** event is fired when a script is about to be executed. Canceling the event prevents the script from executing.

It is a proprietary event specific to Gecko (Firefox).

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

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/beforescriptexecute_event. Licence: CC BY-SA 2.5, code examples CC0.

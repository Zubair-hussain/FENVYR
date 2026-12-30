# Element: afterscriptexecute event

> This is not standard.

> [!WARNING]
> This event was a proposal in an early version of the specification. Do not rely on it.

The **`afterscriptexecute`** event is fired after a script has been executed.

It is a proprietary event specific to Gecko (Firefox).

This event is not cancelable.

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

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/afterscriptexecute_event. Licence: CC BY-SA 2.5, code examples CC0.

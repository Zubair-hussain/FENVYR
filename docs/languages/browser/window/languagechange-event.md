# Window: languagechange event

The **`languagechange`** event is fired at the global scope object when the user's preferred language changes.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("languagechange", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onlanguagechange = (event) => { }
```

## Event type

A generic `Event`.

## Event handler aliases

In addition to the `Window` interface, the event handler property `onlanguagechange` is also available on the following targets:

- `HTMLBodyElement`
- `HTMLFrameSetElement`
- `SVGSVGElement`

## Examples

You can use the `languagechange` event in an `addEventListener` method:

```js
window.addEventListener("languagechange", () => {
  console.log("languagechange event detected!");
});
```

Or use the `onlanguagechange` event handler property (but note that this replaces other event listeners added using `onlanguagechange`, if any):

```js
window.onlanguagechange = (event) => {
  console.log("languagechange event detected!");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/languagechange_event. Licence: CC BY-SA 2.5, code examples CC0.

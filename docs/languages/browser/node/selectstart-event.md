# Node: selectstart event

The **`selectstart`** event of the [Selection API](https://developer.mozilla.org/en-US/docs/Web/API/Selection) is fired when a user starts a new selection.

If the event is canceled, the selection is not changed.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("selectstart", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onselectstart = (event) => { }
```

## Event type

A generic `Event`.

## Examples

```js
// addEventListener version
document.addEventListener("selectstart", () => {
  console.log("Selection started");
});

// onselectstart version (but note that this replaces other event listeners
// added using onselectstart, if any)
document.onselectstart = () => {
  console.log("Selection started.");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Node/selectstart_event. Licence: CC BY-SA 2.5, code examples CC0.

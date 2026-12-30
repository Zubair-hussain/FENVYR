# Window: hashchange event

The **`hashchange`** event is fired when the fragment identifier of the URL has changed (the part of the URL beginning with and following the `#` symbol).

This event does not fire when the hash is modified using `history.pushState()` or `history.replaceState()`.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("hashchange", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onhashchange = (event) => { }
```

## Event type

A `HashChangeEvent`. Inherits from `Event`.

## Event handler aliases

In addition to the `Window` interface, the event handler property `onhashchange` is also available on the following targets:

- `HTMLBodyElement`
- `HTMLFrameSetElement`
- `SVGSVGElement`

## Examples

You can use the `hashchange` event in an `addEventListener` method:

```js
window.addEventListener("hashchange", () => {
  console.log("The hash has changed!");
});
```

Or use the `onhashchange` event handler property (but note that this replaces other event listeners added using `onhashchange`, if any):

```js
function locationHashChanged() {
  if (location.hash === "#cool-feature") {
    console.log("You're visiting a cool feature!");
  }
}

window.onhashchange = locationHashChanged;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/hashchange_event. Licence: CC BY-SA 2.5, code examples CC0.

# Window: afterprint event

The **`afterprint`** event is fired after the associated document has started printing or the print preview has been closed.

The `beforeprint` and `afterprint` events allow pages to change their content before printing starts (perhaps to remove a banner, for example) and then revert those changes after printing has completed. In general, you should prefer the use of a [`@media print`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Using#targeting_media_types) CSS at-rule, but it may be necessary to use these events in some cases.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("afterprint", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onafterprint = (event) => { }
```

## Event type

A generic `Event`.

## Examples

Using `addEventListener()`:

```js
window.addEventListener("afterprint", (event) => {
  console.log("After print");
});
```

Using the `onafterprint` event handler property (but note that this replaces other event listeners added using `onafterprint`, if any):

```js
window.onafterprint = (event) => {
  console.log("After print");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/afterprint_event. Licence: CC BY-SA 2.5, code examples CC0.

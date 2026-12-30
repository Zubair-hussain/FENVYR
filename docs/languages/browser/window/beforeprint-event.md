# Window: beforeprint event

The **`beforeprint`** event is fired when the associated document is about to be printed or previewed for printing.

The `afterprint` and `beforeprint` events allow pages to change their content before printing starts (perhaps to remove a banner, for example) and then revert those changes after printing has completed. In general, you should prefer the use of a [`@media print`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Using#targeting_media_types) CSS at-rule, but it may be necessary to use these events in some cases.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("beforeprint", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onbeforeprint = (event) => { }
```

## Event type

A generic `Event`.

## Examples

Using `addEventListener()`:

```js
window.addEventListener("beforeprint", (event) => {
  console.log("Before print");
});
```

Using the `onbeforeprint` event handler property (but note that this replaces other event listeners added using `onbeforeprint`, if any):

```js
window.onbeforeprint = (event) => {
  console.log("Before print");
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/beforeprint_event. Licence: CC BY-SA 2.5, code examples CC0.

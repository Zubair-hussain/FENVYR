# Window: orientationchange event

The `orientationchange` event is fired when the orientation of the device has changed.

This event is not cancelable and does not bubble.

This event is deprecated. Listen for the `change` event of the `ScreenOrientation` interface instead.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("orientationchange", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onorientationchange = (event) => { }
```

## Event type

A generic `Event`.

## Example

You can use the `orientationchange` event in an `addEventListener` method:

```js
window.addEventListener("orientationchange", (event) => {
  console.log(
    `the orientation of the device is now ${event.target.screen.orientation.angle}`,
  );
});
```

Or use the `onorientationchange` event handler property (but note that this replaces other event listeners added using `onorientationchange`, if any):

```js
window.onorientationchange = (event) => {
  console.log(
    `the orientation of the device is now ${event.target.screen.orientation.angle}`,
  );
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/orientationchange_event. Licence: CC BY-SA 2.5, code examples CC0.

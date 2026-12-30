# Window: fence property

The `fence` read-only property of the `Window` interface returns a `Fence` object instance for the current document context.

`Fence` objects are only available to documents embedded inside `<fencedframe>`s (loaded via `FencedFrameConfig`s) or `<iframe>`s (loaded via opaque URNs).

> [!NOTE]
> See [How do `<fencedframe>`s work?](https://developer.mozilla.org/en-US/docs/Web/API/Fenced_frame_API#how_do_fencedframes_work) for some description around `FencedFrameConfig`s and opaque URNs.

## Value

A `Fence` object instance, or `null` if the document context does not have access to a `Fence` object.

## Examples

```js
window.fence.reportEvent({
  eventType: "click",
  eventData: JSON.stringify({ clickX: "123", clickY: "456" }),
  destination: ["buyer", "seller"],
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/fence. Licence: CC BY-SA 2.5, code examples CC0.

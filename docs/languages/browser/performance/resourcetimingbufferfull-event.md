# Performance: resourcetimingbufferfull event

The `resourcetimingbufferfull` event is fired when the browser's [resource timing buffer](https://developer.mozilla.org/en-US/docs/Web/API/Performance/setResourceTimingBufferSize) is full.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("resourcetimingbufferfull", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onresourcetimingbufferfull = (event) => { }
```

## Event type

A generic `Event`.

## Examples

### Increasing size when buffer is full

The following example listens for the `resourcetimingbufferfull` event and increases the buffer size using the `setResourceTimingBufferSize()` method.

```js
function increaseFilledBufferSize(event) {
  console.log(
    "WARNING: Resource Timing Buffer is FULL! Increasing buffer size to 500.",
  );
  performance.setResourceTimingBufferSize(500);
}

performance.addEventListener(
  "resourcetimingbufferfull",
  increaseFilledBufferSize,
);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Performance/resourcetimingbufferfull_event. Licence: CC BY-SA 2.5, code examples CC0.

# SourceBufferList

The **`SourceBufferList`** interface represents a simple container list for multiple `SourceBuffer` objects.

The source buffer list containing the `SourceBuffer`s appended to a particular `MediaSource` can be retrieved using the `MediaSource.sourceBuffers` property.

The individual source buffers can be accessed using the [bracket notation](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors#bracket_notation) `[]`.

## Instance properties

- `SourceBufferList.length` (read-only)
  - : Returns the number of `SourceBuffer` objects in the list.

## Instance methods

_Inherits methods from its parent interface, `EventTarget`._

## Events

- `addsourcebuffer`
  - : Fired when a `SourceBuffer` is added to the list.
- `removesourcebuffer`
  - : Fired when a `SourceBuffer` is removed from the list.

## Examples

This example shows how to access the active source buffers of the `MediaSource` connected to an already playing `HTMLVideoElement`.

```js
// Video is an already playing video using a MediaSource srcObject
const video = document.querySelector("video");
const mediaSource = video.srcObject;
const sourceBufferList = mediaSource.activeSourceBuffers;
for (const sourceBuffer of sourceBufferList) {
  // Do something with each SourceBuffer, such as call abort()
  sourceBuffer.abort();
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SourceBufferList. Licence: CC BY-SA 2.5, code examples CC0.

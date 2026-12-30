# XRAnchor

> This is experimental.

The **`XRAnchor`** interface creates anchors which keep track of the pose that is fixed relative to the real world. With anchors, you can specify poses in the world that need to be updated to correctly reflect the evolving understanding of the world, such that the poses remain aligned with the same place in the physical world. That helps to build an illusion that the placed objects are really present in the user's environment.

## Instance properties

- `XRAnchor.anchorSpace` (read-only) (experimental)
  - : Returns an `XRSpace` object to locate the anchor relative to other `XRSpace` objects.

## Instance methods

- `XRAnchor.delete()` (experimental)
  - : Removes the anchor.

## Examples

### Requesting a session with anchors enabled

```js
navigator.xr.requestSession("immersive-ar", {
  requireFeatures: ["anchors"],
});
```

### Adding anchors

You can use `XRFrame.createAnchor()` to create an anchor.

```js
frame.createAnchor(anchorPose, referenceSpace).then(
  (anchor) => {
    // Do stuff with the anchor (assign objects that will be relative to this anchor)
  },
  (error) => {
    console.error(`Could not create anchor: ${error}`);
  },
);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRAnchor. Licence: CC BY-SA 2.5, code examples CC0.

# WindowControlsOverlayGeometryChangeEvent

> This is experimental.

The **`WindowControlsOverlayGeometryChangeEvent`** interface of the [Window Controls Overlay API](https://developer.mozilla.org/en-US/docs/Web/API/Window_Controls_Overlay_API) is passed to `geometrychange` when the size or visibility of a desktop Progress Web App's title bar region changes.

## Constructor

- `WindowControlsOverlayGeometryChangeEvent()` (experimental)
  - : Creates a `WindowControlsOverlayGeometryChangeEvent` event with the given parameters.

## Instance properties

_Also inherits properties from its parent `Event`_.

- `WindowControlsOverlayGeometryChangeEvent.titlebarAreaRect` (read-only) (experimental)
  - : A `DOMRect` representing the position and size of the title bar region.
- `WindowControlsOverlayGeometryChangeEvent.visible` (read-only) (experimental)
  - : A Boolean that indicates whether the window controls overlay is visible or not.

## Examples

The following example shows how to use a `WindowControlsOverlayGeometryChangeEvent` instance by adding an
event handler on the `Navigator.windowControlsOverlay` property, to listen to geometry changes of a PWA's title bar region.

```js
if ("windowControlsOverlay" in navigator) {
  navigator.windowControlsOverlay.addEventListener(
    "geometrychange",
    (event) => {
      if (event.visible) {
        const rect = event.titlebarAreaRect;
        // Do something with the coordinates of the title bar area.
      }
    },
  );
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WindowControlsOverlayGeometryChangeEvent. Licence: CC BY-SA 2.5, code examples CC0.

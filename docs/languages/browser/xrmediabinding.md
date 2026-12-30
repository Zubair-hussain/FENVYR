# XRMediaBinding

> This is experimental.

The **`XRMediaBinding`** interface is used to create layers that display the content of an `HTMLVideoElement`.

> [!NOTE]
> Only the video frames will be displayed in the layer. Video controls need to be implemented separately and must be drawn in another layer.

## Constructor

- `XRMediaBinding()` (experimental)
  - : Creates a new `XRMediaBinding` object for the specified `XRSession`.

## Instance methods

- `XRMediaBinding.createCylinderLayer()` (experimental)
  - : Returns an `XRCylinderLayer` object bound to an `HTMLVideoElement`.
- `XRMediaBinding.createEquirectLayer()` (experimental)
  - : Returns an `XREquirectLayer` object bound to an `HTMLVideoElement`.
- `XRMediaBinding.createQuadLayer()` (experimental)
  - : Returns an `XRQuadLayer` object bound to an `HTMLVideoElement`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRMediaBinding. Licence: CC BY-SA 2.5, code examples CC0.

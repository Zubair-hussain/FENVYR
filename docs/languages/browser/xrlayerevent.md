# XRLayerEvent

> This is experimental.

The **`XRLayerEvent`** interface of the [WebXR Device API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API) is the event type for events related to a change of state of an `XRLayer` object. These events occur, for example, when the layer needs to be redrawn.

## Constructor

- `XRLayerEvent()` (experimental)
  - : Creates and returns a new `XRLayerEvent` object.

## Instance properties

_In addition to properties inherited from its parent interface, `Event`, `XRLayerEvent` provides the following:_

- `layer` (read-only) (experimental)
  - : The `XRLayer` which generated the event.

## Instance methods

_While `XRSessionEvent` defines no methods, it inherits methods from its parent interface, `Event`._

## Event types

_The following events are represented using the `XRLayerEvent` interface, and are permitted values for its `type` parameter._

### `redraw` event

The `redraw` event is tent to the layer object when the underlying resources of the layer are lost or when the XR Compositor can no longer reproject the layer. If this event is sent, authors should redraw the content of the layer in the next XR animation frame. It is available on the following layer objects:

- `XRQuadLayer`: `redraw`
- `XRCylinderLayer`: `redraw`
- `XREquirectLayer`: `redraw`
- `XRCubeLayer`: `redraw`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRLayerEvent. Licence: CC BY-SA 2.5, code examples CC0.

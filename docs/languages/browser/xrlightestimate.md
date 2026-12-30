# XRLightEstimate

> This is experimental.

The **`XRLightEstimate`** interface of the [WebXR Device API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API) provides the estimated lighting values for an `XRLightProbe` at the time represented by an `XRFrame`.

To get an `XRLightEstimate` object, call the `XRFrame.getLightEstimate()` method.

## Instance properties

- `XRLightEstimate.primaryLightDirection` (read-only) (experimental)
  - : A `DOMPointReadOnly` representing the direction to the primary light source from the `probeSpace` of an `XRLightProbe`.
- `XRLightEstimate.primaryLightIntensity` (read-only) (experimental)
  - : A `DOMPointReadOnly` (with the `x`, `y`, `z` values mapped to RGB) representing the intensity of the primary light source from the `probeSpace` of an `XRLightProbe`.
- `XRLightEstimate.sphericalHarmonicsCoefficients` (read-only) (experimental)
  - : A `Float32Array` containing 9 spherical harmonics coefficients.

## Instance methods

None.

## Examples

### Getting an `XRLightProbe` object

First, use the `XRSession.requestLightProbe()` method to get a light probe from a session.
Then, within an `XRFrame` loop, the `getLightEstimate()` method will return a `XRLightEstimate` object containing the lighting values for each frame.

```js
const lightProbe = await xrSession.requestLightProbe();

// frame loop
function onXRFrame(time, xrFrame) {
  let lightEstimate = xrFrame.getLightEstimate(lightProbe);

  // Use light estimate data to light the scene

  // Available properties
  lightEstimate.sphericalHarmonicsCoefficients;
  lightEstimate.primaryLightDirection;
  lightEstimate.primaryLightIntensity;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XRLightEstimate. Licence: CC BY-SA 2.5, code examples CC0.

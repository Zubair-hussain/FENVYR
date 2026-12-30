# HTMLGeolocationElement: Description

The `HTMLGeolocationElement` interface represents the `<geolocation>` element, which creates an interactive control to allow the user to share their location data with the page.

When the user activates the control, they are presented with a dialog box that asks them for permission to share their location data. If they grant permission, the browser will attempt to retrieve the user's location data using the Geolocation API in the background.

By default, the browser requests location data once, as if the `Geolocation.getCurrentPosition()` method was called. However, if the [`watch`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/geolocation#watch) attribute is set to `true`, the browser updates the data whenever the device position changes, as if `Geolocation.watchPosition()` was called.

When the data request returns, the `location` event fires, allowing you to respond appropriately, for example by grabbing the data and plotting the location on a map.

- If location data is successfully retrieved, it is available in the `HTMLGeolocationElement.position` property, which contains a `GeolocationPosition` object.
- If data retrieval is unsuccessful, error information is available in the `HTMLGeolocationElement.error` property, which contains a `GeolocationPositionError` object.

The `promptaction` and `promptdismiss` events allow you to respond to the user's interactions with the `<geolocation>` dialog box, for example to ask them to make a different choice if they denied permission to access the data.

When a `<geolocation>` element is invalid (see [invalidation and blocking](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Permission_elements#validation_and_blocking)), it is prevented from functioning. You can check whether it is invalid by querying the `HTMLGeolocationElement.isValid` property. You can also return the reason why it is invalid via the `HTMLGeolocationElement.invalidReason` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLGeolocationElement. Licence: CC BY-SA 2.5, code examples CC0.

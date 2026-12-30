# HTMLGeolocationElement: Instance properties

_Also inherits properties from its parent interface, `HTMLElement`._

- `autolocate` (experimental)
  - : A boolean value indicating whether the browser should immediately request location data when the `<geolocation>` element is rendered, provided permission is previously granted. Reflects the value of the `<geolocation>` [`autolocate`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/geolocation#autolocate) attribute.
- `error` (read-only) (experimental)
  - : A `GeolocationPositionError` object representing error information, in the event of a failure to retrieve data.
- `initialPermissionStatus` (read-only) (experimental) (deprecated)
  - : An enumerated value representing the permission status for the `geolocation` feature when the page first loads.
- `invalidReason` (read-only) (experimental)
  - : An enumerated value representing the reason why the `<install>` element is invalid.
- `isValid` (read-only) (experimental)
  - : A boolean value indicating whether the `<geolocation>` element is valid or invalid.
- `permissionStatus` (read-only) (experimental)
  - : A string representing the current permission status for the `geolocation` feature.
- `position` (read-only) (experimental)
  - : A `GeolocationPosition` object representing the user's position, in the event of successful location data retrieval.
- `watch` (experimental)
  - : A boolean value indicating whether the browser should continuously update the user's location data whenever the position of their device changes, or only retrieve it once. Reflects the value of the `<geolocation>` [`watch`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/geolocation#watch) attribute.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLGeolocationElement. Licence: CC BY-SA 2.5, code examples CC0.

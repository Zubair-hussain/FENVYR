# HTMLGeolocationElement: Events

_Also inherits events from its parent interface, `HTMLElement`._

- `location` (experimental)
  - : Fired whenever the browser receives location data, or error information when the location data request was unsuccessful.
- `promptaction` (experimental)
  - : Fired whenever the user activates the `<geolocation>` element and selects an option from the resulting dialog, either to grant or deny `geolocation` permission.
- `promptdismiss` (experimental)
  - : Fired whenever the user activates the `<geolocation>` element and dismisses the resulting dialog, by pressing the "close" button or the <kbd>Esc</kbd> key.
- `validationstatuschange` (experimental)
  - : Fired whenever the `<geolocation>` element's validation status changes. This change is reflected in a change to the `invalidReason` property and, if the element has become valid or invalid, also in a change to the `isValid` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLGeolocationElement. Licence: CC BY-SA 2.5, code examples CC0.

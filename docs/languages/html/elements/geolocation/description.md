# `<geolocation>` HTML geolocation element: Description

The `<geolocation>` element provides a declarative browser-defined control for sharing location data. In Chrome, for example, the button features a "map pin" icon and intuitive text ("Use location" in English content). It is a [permission element](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Permission_elements).

It also allows for intuitive management of user permissions.
For example, in Chrome, if the user previously denied permission to access location data, or dismissed the permission dialog without making a choice, they are free to press the button again to update their choice.
In cases where they previously denied permission, subsequent dialogs will inform them that they previously didn't allow location data to be shared, and ask them whether they want to continue not allowing it, or to allow it.

The element's DOM API interface, `HTMLGeolocationElement`, provides features to access returned position data, current permission status, and errors if the data retrieval was unsuccessful, reducing the amount of JavaScript logic that needs to be written. It also has events available to run code in response to location data being received, changes in permission status, and user interactions with the permission dialog.

> [!NOTE]
> For performance reasons, a maximum of three `<geolocation>` elements are allowed on any one page. If this quota is exceeded, all `<geolocation>` elements have their functionality disabled.

See our [Permission elements](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Permission_elements) guide for more information on features that `<geolocation>` shares with the other permission elements, such as setting the button language, including fallback content, validation and blocking mechanism, styling restrictions, and accessibility features.

### Relationship with the Geolocation API

The [Geolocation API](https://developer.mozilla.org/en-US/docs/Web/API/Geolocation_API) provides an older alternative for handling location data. This API has some shortcomings that the `<geolocation>` element aims to solve, most notably that the UI and underlying logic for requesting the data needs to be implemented from scratch each time, and the handling of permissions can be unintuitive.

The `<geolocation>` element uses features of the Geolocation API in the background. By default, the browser requests location data once, as if the `Geolocation.getCurrentPosition()` method was called. However, if the `watch` attribute is set to `true`, the browser updates the data whenever the device position changes, as if `Geolocation.watchPosition()` was called.

If data is successfully retrieved, it is available in the `HTMLGeolocationElement.position` property, which contains a `GeolocationPosition` object. If data retrieval is unsuccessful, error information is available in the `HTMLGeolocationElement.error` property, which contains a `GeolocationPositionError` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/geolocation. Licence: CC BY-SA 2.5, code examples CC0.

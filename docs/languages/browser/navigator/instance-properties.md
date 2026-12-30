# Navigator: Instance properties

_Doesn't inherit any properties._

### Standard properties

- `Navigator.audioSession` (read-only) (experimental)
  - : Returns an `AudioSession` object that can be used to control how audio from the web application interacts with other audio playing on the device.
- `Navigator.bluetooth` (read-only) (experimental)
  - : Returns a `Bluetooth` object for the current document, providing access to [Web Bluetooth API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Bluetooth_API) functionality.
- `Navigator.clipboard` (read-only)
  - : Returns a `Clipboard` object that provides read and write access to the system clipboard.
- `Navigator.connection` (read-only)
  - : Returns a `NetworkInformation` object containing information about the network connection of a device.
- `Navigator.contacts` (read-only) (experimental)
  - : Returns a `ContactsManager` interface which allows users to select entries from their contact list and share limited details of the selected entries with a website or application.
- `Navigator.cookieEnabled` (read-only)
  - : Returns false if setting a cookie will be ignored and true otherwise.
- `Navigator.credentials` (read-only)
  - : Returns the `CredentialsContainer` interface which exposes methods to request credentials and notify the user agent when interesting events occur such as successful sign in or sign out.
- `Navigator.deviceMemory` (read-only)  (not standard)
  - : Returns the amount of device memory in gigabytes. This value is an approximation given by rounding to the nearest power of 2 and dividing that number by 1024.
- `Navigator.devicePosture` (read-only) (experimental)
  - : Returns the browser's `DevicePosture` object, which allows developers to query the device's current posture (that is, whether the viewport is in a flat or folded state) and run code in response to posture changes.
- `Navigator.geolocation` (read-only)
  - : Returns a `Geolocation` object allowing accessing the location of the device.
- `Navigator.gpu` (read-only)
  - : Returns the `GPU` object for the current browsing context. The entry point for the `WebGPU API`.
- `Navigator.hardwareConcurrency` (read-only)
  - : Returns the number of logical processor cores available.
- `Navigator.hid` (read-only) (experimental)
  - : Returns an `HID` object providing methods for connecting to HID devices, listing attached HID devices, and event handlers for connected HID devices.
- `Navigator.ink` (read-only) (experimental)
  - : Returns an `Ink` object for the current document, providing access to [Ink API](https://developer.mozilla.org/en-US/docs/Web/API/Ink_API) functionality.
- `Navigator.keyboard` (read-only) (experimental)
  - : Returns a `Keyboard` object which provides access to functions that retrieve keyboard layout maps and toggle capturing of key presses from the physical keyboard.
- `Navigator.language` (read-only)
  - : Returns a string representing the preferred language of the user, usually the language of the browser UI. The `null` value is returned when this is unknown.
- `Navigator.languages` (read-only)
  - : Returns an array of strings representing the languages known to the user, by order of preference.
- `Navigator.locks` (read-only)
  - : Returns a `LockManager` object that provides methods for requesting a new `Lock` object and querying for an existing `Lock` object.
- `Navigator.login` (read-only)
  - : Provides access to the browser's `NavigatorLogin` object, which a federated identity provider (IdP) can use to set a user's login status when they sign into or out of the IdP. See [Federated Credential Management (FedCM) API](https://developer.mozilla.org/en-US/docs/Web/API/FedCM_API) for more details.
- `Navigator.maxTouchPoints` (read-only)
  - : Returns the maximum number of simultaneous touch contact points are supported by the current device.
- `Navigator.mediaCapabilities` (read-only)
  - : Returns a `MediaCapabilities` object that can expose information about the decoding and encoding capabilities for a given format and output capabilities.
- `Navigator.mediaDevices` (read-only)
  - : Returns a reference to a `MediaDevices` object which can then be used to get information about available media devices (`MediaDevices.enumerateDevices()`), find out what constrainable properties are supported for media on the user's computer and user agent (`MediaDevices.getSupportedConstraints()`), and to request access to media using `MediaDevices.getUserMedia()`.
- `Navigator.mediaSession` (read-only)
  - : Returns `MediaSession` object which can be used to provide metadata that can be used by the browser to present information about the currently-playing media to the user, such as in a global media controls UI.
- `Navigator.onLine` (read-only)
  - : Returns a boolean value indicating whether the browser is working online.
- `Navigator.pdfViewerEnabled` (read-only)
  - : Returns `true` if the browser can display PDF files inline when navigating to them, and `false` otherwise.
- `Navigator.permissions` (read-only)
  - : Returns a `Permissions` object that can be used to query and update permission status of APIs covered by the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API).
- `Navigator.preferences` (read-only) (experimental)
  - : Returns the document's current `PreferenceManager` object, which provides access to [user preference](https://developer.mozilla.org/en-US/docs/Web/API/User_Preferences_API) information.
- `Navigator.presentation` (read-only)
  - : Returns a reference to the `Presentation` API.
- `Navigator.scheduling` (read-only) (experimental)
  - : Returns a `Scheduling` object for the current document.
- `Navigator.serial` (read-only)
  - : Returns a `Serial` object, which represents the entry point into the [Web Serial API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Serial_API) to enable the control of serial ports.
- `Navigator.serviceWorker` (read-only)
  - : Returns a `ServiceWorkerContainer` object, which provides access to registration, removal, upgrade, and communication with the `ServiceWorker` objects for the [associated document](https://html.spec.whatwg.org/multipage/browsers.html#concept-document-window).
- `Navigator.storage` (read-only)
  - : Returns the singleton `StorageManager` object used for managing persistence permissions and estimating available storage on a site-by-site/app-by-app basis.
- `Navigator.usb` (read-only)
  - : Returns a `USB` object for the current document, providing access to [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) functionality.
- `Navigator.userActivation` (read-only)
  - : Returns a `UserActivation` object containing information about the current window's user activation state.
- `Navigator.userAgent` (read-only)
  - : Returns the user agent string for the current browser.
- `Navigator.userAgentData` (read-only) (experimental)
  - : Returns a `NavigatorUAData` object, which gives access to information about the browser and operating system of the user.
- `Navigator.virtualKeyboard` (read-only) (experimental)
  - : Returns a reference to the `VirtualKeyboard` API, to take control of the on-screen virtual keyboard.
- `Navigator.wakeLock` (read-only)
  - : Returns a `WakeLock` interface you can use to request screen wake locks and prevent screen from dimming, turning off, or showing a screen saver.
- `Navigator.webdriver` (read-only)
  - : Indicates whether the user agent is controlled by automation.
- `Navigator.windowControlsOverlay` (read-only)
  - : Returns the `WindowControlsOverlay` interface which exposes information about the geometry of the title bar in desktop Progressive Web Apps, and an event to know whenever it changes.
- `Navigator.xr` (read-only) (experimental)
  - : Returns `XRSystem` object, which represents the entry point into the [WebXR API](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API).

### Deprecated properties

- `Navigator.activeVRDisplays` (read-only) (deprecated) (not standard)
  - : Returns an array containing every `VRDisplay` object that is currently presenting (`VRDisplay.isPresenting` is `true`).
- `Navigator.appCodeName` (read-only)
  - : Always returns `'Mozilla'`, in any browser.
- `Navigator.appName` (read-only)
  - : Always returns `'Netscape'`, in any browser.
- `Navigator.appVersion` (read-only)
  - : Returns the version of the browser as a string. Do not rely on this property to return the correct value.
- `Navigator.doNotTrack` (read-only) (deprecated) (not standard)
  - : Reports the value of the user's do-not-track preference. When this value is "1", your website or application should not track the user.
- `Navigator.mimeTypes` (read-only)
  - : Returns a `MimeTypeArray` listing the MIME types supported by the browser.
- `Navigator.oscpu` (read-only)
  - : Returns a string that represents the current operating system.
- `Navigator.platform` (read-only)
  - : Returns a string representing the platform of the browser. Do not rely on this function to return a significant value.
- `Navigator.plugins` (read-only)
  - : Returns a `PluginArray` listing the plugins installed in the browser.
- `Navigator.product` (read-only)
  - : Always returns `'Gecko'`, in any browser.
- `Navigator.productSub` (read-only)
  - : Returns either the string `'20030107'`, or `'"20100101'`.
- `Navigator.vendor` (read-only)
  - : Returns either the empty string, `'Apple Computer Inc.'`, or `'Google Inc.'`.
- `Navigator.vendorSub` (read-only)
  - : Always returns the empty string.

### Non-standard properties

- `Navigator.buildID` (read-only) (not standard)
  - : Returns the build identifier of the browser. In modern browsers this property now returns a fixed timestamp as a privacy measure, e.g., `20181001000000` in Firefox 64 onwards.
- `Navigator.globalPrivacyControl` (read-only)
  - : Returns a boolean indicating a user's consent to their information being shared or sold.
- `Navigator.standalone` (read-only) (not standard)
  - : Returns a boolean indicating whether the browser is running in standalone mode. Available on Apple's iOS Safari only.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator. Licence: CC BY-SA 2.5, code examples CC0.

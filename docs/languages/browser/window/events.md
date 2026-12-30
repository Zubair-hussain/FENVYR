# Window: Events

Listen to these events using [`addEventListener()`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) or by assigning an event listener to the `oneventname` property of this interface. In addition to the events listed below, many events can bubble from the `Document` contained in the window object.

- `error`
  - : Fired when a resource failed to load, or can't be used. For example, if a script has an execution error or an image can't be found or is invalid.
- `languagechange`
  - : Fired at the global scope object when the user's preferred language changes.
- `resize`
  - : Fired when the window has been resized.
- `storage`
  - : Fired when a storage area (`localStorage` or `sessionStorage`) has been modified in the context of another document.

### Connection events

- `offline`
  - : Fired when the browser has lost access to the network and the value of `navigator.onLine` has switched to `false`.
- `online`
  - : Fired when the browser has gained access to the network and the value of `navigator.onLine` has switched to `true`.

### Device orientation events

- `devicemotion`
  - : Fired at a regular interval, indicating the amount of physical force of acceleration the device is receiving and the rate of rotation, if available.
- `deviceorientation`
  - : Fired when fresh data is available from the magnetometer orientation sensor about the current orientation of the device as compared to the Earth coordinate frame.
- `deviceorientationabsolute`
  - : Fired when fresh data is available from the magnetometer orientation sensor about the current absolute orientation of the device as compared to the Earth coordinate frame.

### Focus events

- `blur`
  - : Fired when the window has lost focus.
- `focus`
  - : Fired when the window has gained focus.

### Gamepad events

- `gamepadconnected`
  - : Fired when the browser detects that a gamepad has been connected or the first time a button/axis of the gamepad is used.
- `gamepaddisconnected`
  - : Fired when the browser detects that a gamepad has been disconnected.

### History events

- `hashchange`
  - : Fired when the fragment identifier of the URL has changed (the part of the URL beginning with and following the `#` symbol).
- `pagehide`
  - : Sent when the browser hides the current document while in the process of switching to displaying in its place a different document from the session's history. This happens, for example, when the user clicks the Back button or when they click the Forward button to move ahead in session history.
- `pagereveal`
  - : Fired when a document is first rendered, either when loading a fresh document from the network or activating a document (either from [back/forward cache](https://developer.mozilla.org/en-US/docs/Glossary/bfcache) (bfcache) or [prerender](https://developer.mozilla.org/en-US/docs/Glossary/Prerender)).
- `pageshow`
  - : Sent when the browser makes the document visible due to navigation tasks, including not only when the page is first loaded, but also situations such as the user navigating back to the page after having navigated to another within the same tab.
- `pageswap`
  - : Fired when a document is about to be unloaded due to a navigation.
- `popstate`
  - : Fired when the active history entry changes.

### Load & unload events

- `beforeunload`
  - : Fired when the window, the document and its resources are about to be unloaded.
- `load`
  - : Fired when the whole page has loaded, including all dependent resources such as stylesheets images.
- `unload`
  - : Fired when the document or a child resource is being unloaded.

### Manifest events

- `appinstalled`
  - : Fired when the browser has successfully installed a page as an application.
- `beforeinstallprompt`
  - : Fired when a user is about to be prompted to install a web application.

### Messaging events

- `message`
  - : Fired when the window receives a message, for example from a call to `Window.postMessage()` from another browsing context.
- `messageerror`
  - : Fired when a `Window` object receives a message that can't be deserialized.

### Print events

- `afterprint`
  - : Fired after the associated document has started printing or the print preview has been closed.
- `beforeprint`
  - : Fired when the associated document is about to be printed or previewed for printing.

### Promise rejection events

- `rejectionhandled`
  - : Sent every time a JavaScript `Promise` is rejected, regardless of whether or not there is a handler in place to catch the rejection.
- `unhandledrejection`
  - : Sent when a JavaScript `Promise` is rejected but there is no handler in place to catch the rejection.

### Scroll events

- `scrollsnapchange` (experimental)
  - : Fired on the scroll container at the end of a scrolling operation when a new scroll snap target has been selected.
- `scrollsnapchanging` (experimental)
  - : Fired on the scroll container when the browser determines a new scroll snap target is pending, i.e., it will be selected when the current scroll gesture ends.

### Deprecated events

- `orientationchange` (deprecated)
  - : Fired when the orientation of the device has changed.
- `vrdisplayactivate` (deprecated) (not standard)
  - : Fired when a display is able to be presented to.
- `vrdisplayconnect` (deprecated) (not standard)
  - : Fired when a compatible VR device has been connected to the computer.
- `vrdisplaydisconnect` (deprecated) (not standard)
  - : Fired when a compatible VR device has been disconnected from the computer.
- `vrdisplaydeactivate` (deprecated) (not standard)
  - : Fired when a display can no longer be presented to.
- `vrdisplaypresentchange` (deprecated) (not standard)
  - : Fired when the presenting state of a VR device changes — i.e., goes from presenting to not presenting, or vice versa.

### Bubbled events

Not all events that bubble can reach the `Window` object. Only the following do and can be listened for on the `Window` object:

- `abort`
- `auxclick`
- `beforeinput`
- `beforematch`
- `beforetoggle`
- `cancel`
- `canplay`
- `canplaythrough`
- `change`
- `click`
- `close`
- `contextlost`
- `contextmenu`
- `contextrestored`
- `copy`
- `cuechange`
- `cut`
- `dblclick`
- `drag`
- `dragend`
- `dragenter`
- `dragleave`
- `dragover`
- `dragstart`
- `drop`
- `durationchange`
- `emptied`
- `ended`
- `formdata`
- `input`
- `invalid`
- `keydown`
- `keypress`
- `keyup`
- `loadeddata`
- `loadedmetadata`
- `loadstart`
- `mousedown`
- `mouseenter`
- `mouseleave`
- `mousemove`
- `mouseout`
- `mouseover`
- `mouseup`
- `paste`
- `pause`
- `play`
- `playing`
- `progress`
- `ratechange`
- `reset`
- `scrollend`
- `securitypolicyviolation`
- `seeked`
- `seeking`
- `select`
- `slotchange`
- `stalled`
- `submit`
- `suspend`
- `timeupdate`
- `toggle`
- `volumechange`
- `waiting`
- `wheel`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window. Licence: CC BY-SA 2.5, code examples CC0.

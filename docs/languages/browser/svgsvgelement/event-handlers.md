# SVGSVGElement: Event handlers

The following `Window` `onXYZ` event handler properties are also available as aliases targeting the `window` object. However, it is advised to listen to them on the `window` object directly rather than on `SVGSVGElement`.

> [!NOTE]
> Using `addEventListener()` on `SVGSVGElement` will not work for the `onXYZ` event handlers listed below. Listen to the events on the `window` object instead.

- `SVGSVGElement.onafterprint`
  - : Fired after the associated document has started printing or the print preview has been closed.
- `SVGSVGElement.onbeforeprint`
  - : Fired when the associated document is about to be printed or previewed for printing.
- `SVGSVGElement.onbeforeunload`
  - : Fired when the window, the document and its resources are about to be unloaded.
- `SVGSVGElement.ongamepadconnected`
  - : Fired when the browser detects that a gamepad has been connected or the first time a button/axis of the gamepad is used.
- `SVGSVGElement.ongamepaddisconnected`
  - : Fired when the browser detects that a gamepad has been disconnected.
- `SVGSVGElement.onhashchange`
  - : Fired when the fragment identifier of the URL has changed (the part of the URL beginning with and following the `#` symbol).
- `SVGSVGElement.onlanguagechange`
  - : Fired when the user's preferred language changes.
- `SVGSVGElement.onmessage`
  - : Fired when the window receives a message, for example from a call to [`Window.postMessage()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/postMessage) from another browsing context.
- `SVGSVGElement.onmessageerror`
  - : Fired when the window receives a message that can't be deserialized.
- `SVGSVGElement.onoffline`
  - : Fired when the browser has lost access to the network and the value of `Navigator.onLine` switches to `false`.
- `SVGSVGElement.ononline`
  - : Fired when the browser has gained access to the network and the value of `Navigator.onLine` switches to `true`.
- `SVGSVGElement.onpagehide`
  - : Fired when the browser hides the current page in the process of presenting a different page from the session's history.
- `SVGSVGElement.onpageshow`
  - : Fired when the browser displays the window's document due to navigation.
- `SVGSVGElement.onpopstate`
  - : Fired when the active history entry changes while the user navigates the session history.
- `SVGSVGElement.onrejectionhandled`
  - : Fired whenever a JavaScript `Promise` is rejected and the rejection has been handled.
- `SVGSVGElement.onstorage`
  - : Fired when a storage area (`localStorage`) has been modified in the context of another document.
- `SVGSVGElement.onunhandledrejection`
  - : Fired whenever a `Promise` is rejected but the rejection was not handled.
- `SVGSVGElement.onunload`
  - : Fired when the document is being unloaded.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGSVGElement. Licence: CC BY-SA 2.5, code examples CC0.

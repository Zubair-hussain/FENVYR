# `<body>` HTML document body element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes), event attributes, and deprecated attributes:

### Event attributes

> [!NOTE]
> Each of the below event attribute names is linked to its equivalent `Window` interface event. You can listen to these events using [`addEventListener()`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) instead of adding the `oneventname` attribute to the `<body>` element.

- [`onafterprint`](https://developer.mozilla.org/en-US/docs/Web/API/Window/afterprint_event)
  - : Function to call after the user has printed the document.
- [`onbeforeprint`](https://developer.mozilla.org/en-US/docs/Web/API/Window/beforeprint_event)
  - : Function to call when the user requests printing of the document.
- [`onbeforeunload`](https://developer.mozilla.org/en-US/docs/Web/API/Window/beforeunload_event)
  - : Function to call when the document is about to be unloaded.
- [`onblur`](https://developer.mozilla.org/en-US/docs/Web/API/Window/blur_event)
  - : Function to call when the document loses focus.
- [`onerror`](https://developer.mozilla.org/en-US/docs/Web/API/Window/error_event)
  - : Function to call when the document fails to load properly.
- [`onfocus`](https://developer.mozilla.org/en-US/docs/Web/API/Window/focus_event)
  - : Function to call when the document receives focus.
- [`onhashchange`](https://developer.mozilla.org/en-US/docs/Web/API/Window/hashchange_event)
  - : Function to call when the fragment identifier part (starting with the hash (`'#'`) character) of the document's current address has changed.
- [`onlanguagechange`](https://developer.mozilla.org/en-US/docs/Web/API/Window/languagechange_event)
  - : Function to call when the preferred languages changed.
- [`onload`](https://developer.mozilla.org/en-US/docs/Web/API/Window/load_event)
  - : Function to call when the document has finished loading.
- [`onmessage`](https://developer.mozilla.org/en-US/docs/Web/API/Window/message_event)
  - : Function to call when the document has received a message.
- [`onmessageerror`](https://developer.mozilla.org/en-US/docs/Web/API/Window/messageerror_event)
  - : Function to call when the document has received a message that cannot be deserialized.
- [`onoffline`](https://developer.mozilla.org/en-US/docs/Web/API/Window/offline_event)
  - : Function to call when network communication has failed.
- [`ononline`](https://developer.mozilla.org/en-US/docs/Web/API/Window/online_event)
  - : Function to call when network communication has been restored.
- [`onpageswap`](https://developer.mozilla.org/en-US/docs/Web/API/Window/pageswap_event)
  - : Function to call when you navigate across documents, when the previous document is about to unload.
- [`onpagehide`](https://developer.mozilla.org/en-US/docs/Web/API/Window/pagehide_event)
  - : Function to call when the browser hides the current page in the process of presenting a different page from the session's history.
- [`onpagereveal`](https://developer.mozilla.org/en-US/docs/Web/API/Window/pagereveal_event)
  - : Function to call when a document is first rendered, either when loading a fresh document from the network or activating a document.
- [`onpageshow`](https://developer.mozilla.org/en-US/docs/Web/API/Window/pageshow_event)
  - : Function to call when the browser displays the window's document due to navigation.
- [`onpopstate`](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event)
  - : Function to call when the user has navigated session history.
- [`onresize`](https://developer.mozilla.org/en-US/docs/Web/API/Window/resize_event)
  - : Function to call when the document has been resized.
- [`onrejectionhandled`](https://developer.mozilla.org/en-US/docs/Web/API/Window/rejectionhandled_event)
  - : Function to call when a JavaScript `Promise` is handled late.
- [`onstorage`](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event)
  - : Function to call when the storage area has changed.
- [`onunhandledrejection`](https://developer.mozilla.org/en-US/docs/Web/API/Window/unhandledrejection_event)
  - : Function to call when a JavaScript `Promise` that has no rejection handler is rejected.
- [`onunload`](https://developer.mozilla.org/en-US/docs/Web/API/Window/unload_event) (deprecated)
  - : Function to call when the document is going away.

### Deprecated attributes

> [!WARNING]
> Do not use these deprecated attributes; opt for the CSS alternatives listed with each deprecated attribute instead.

- `alink` (deprecated)
  - : Color of text for hyperlinks when selected.
    Use the CSS `color` property in conjunction with the `:active` and `:focus` pseudo-classes instead.
- `background` (deprecated)
  - : URI of an image to use as a background.
    Use the CSS `background-image` property instead.
- `bgcolor` (deprecated)
  - : Background color for the document.
    Use the CSS `background-color` property instead.
- `bottommargin` (deprecated)
  - : Ignored.
- `leftmargin` (deprecated)
  - : The margin of the left and right of the body.
    Use the CSS `margin-left` and `margin-right` properties (or the logical `margin-inline` property) instead.
- `link` (deprecated)
  - : Color of text for unvisited hypertext links.
    Use the CSS `color` property in conjunction with the `:link` pseudo-class instead.
- `rightmargin` (deprecated)
  - : Ignored.
- `text` (deprecated)
  - : Foreground color of text.
    Use the CSS `color` property instead.
- `topmargin` (deprecated)
  - : The margin of the top and bottom of the body.
    Use the CSS `margin-top` and `margin-bottom` properties (or the logical `margin-block` property) instead.
- `vlink` (deprecated)
  - : Color of text for visited hypertext links.
    Use the CSS `color` property in conjunction with the `:visited` pseudo-class instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/body. Licence: CC BY-SA 2.5, code examples CC0.

# Window: postMessage() method

The **`window.postMessage()`** method safely enables cross-origin communication between `Window` objects; _e.g.,_ between a page and a pop-up that it spawned, or between a page and an iframe embedded within it.

Normally, scripts on different pages are allowed to access each other if and only if the pages they originate from share the same [origin](https://developer.mozilla.org/en-US/docs/Web/API/Location/origin) (also known as the "[same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy)"). `window.postMessage()` provides a controlled mechanism to securely circumvent this restriction (if used properly).

Furthermore, an accessing script must have obtained the window object of the accessed document beforehand. This can occur through methods such as [`window.open()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/open) for popups or [`iframe.contentWindow`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLIFrameElement/contentWindow) for iframes.

Broadly, one window may obtain a reference to another (_e.g.,_ via `targetWindow = window.opener`), and then dispatch a `MessageEvent` on it with `targetWindow.postMessage()`. The receiving window is then free to [handle this event](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#registering_event_handlers) as needed. The arguments passed to `window.postMessage()` (_i.e.,_ the "message") are [exposed to the receiving window through the event object](#the_dispatched_event).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/postMessage. Licence: CC BY-SA 2.5, code examples CC0.

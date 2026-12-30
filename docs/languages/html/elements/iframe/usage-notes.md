# `<iframe>` HTML inline frame element: Usage notes

Each embedded browsing context has its own [document](https://developer.mozilla.org/en-US/docs/Web/API/Document) and allows URL navigations. The navigations of each embedded browsing context are linearized into the [session history](https://developer.mozilla.org/en-US/docs/Web/API/History) of the _topmost_ browsing context. The browsing context that embeds the others is called the _parent browsing context_. The _topmost_ browsing context — the one with no parent — is usually the browser window, represented by the `Window` object.

> [!WARNING]
> Because each browsing context is a complete document environment, every `<iframe>` in a page requires increased memory and other computing resources. While theoretically you can use as many `<iframe>`s as you like, check for performance problems.

### Scripting

Inline frames, like `<frame>` elements, are included in the `window.frames` pseudo-array.

With the DOM `HTMLIFrameElement` object, scripts can access the `window` object of the framed resource via the `contentWindow` property. The `contentDocument` property refers to the `document` inside the `<iframe>`, same as `contentWindow.document`.

From the inside of a frame, a script can get a reference to its parent window with `window.parent`.

Script access to a frame's content is subject to the [same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy).
Scripts cannot access most properties in other `window` objects if the script was loaded from a different origin, including scripts inside a frame accessing the frame's parent.
Cross-origin communication can be achieved using `Window.postMessage()`.

#### Top navigation in cross-origin frames

Scripts running in a same-origin frame can access the `Window.top` property and set `window.top.location` to redirect the top-level page to a new location.
This behavior is referred to as "top navigation".

A cross-origin frame is allowed to redirect the top-level page using `top` only if the frame has sticky activation.
If top navigation is blocked, browsers may either prompt for user permission to redirect or report the error in the developer console (or both).
This restriction by browsers is called _framebusting intervention_.
What this means is that a cross-origin frame can't immediately redirect the top-level page — the user must have previously interacted with the frame or granted permission to redirect.

A sandboxed frame blocks all top navigation unless the `sandbox` attribute values are set to [`allow-top-navigation`](#allow-top-navigation) or [`allow-top-navigation-by-user-activation`](#allow-top-navigation-by-user-activation).
Note that top-navigation permissions are inherited, so a nested frame can perform a top navigation only if its parent frames are also allowed to.

### Embedding PDFs

An `<iframe>` can display a PDF using the browser's built-in PDF viewer. Unlike `<object>`, it does not support child content as a fallback if the PDF cannot be displayed. Provide a link outside the `<iframe>` so users can open the PDF separately.

The [`sandbox`](#sandbox) attribute can prevent the built-in PDF viewer from loading, even with `allow-scripts` or `allow-downloads`. It is not a portable way to add restrictions to a native PDF preview. The browser's PDF viewer already sandboxes all executable content.

### Positioning and scaling

Being a replaced element, the `<iframe>` allows the position of the embedded document within its box to be adjusted using the `object-position` property.

> [!NOTE]
> The `object-fit` property has no effect on `<iframe>` elements.

### `error` and `load` event behavior

The `error` and `load` events fired on `<iframe>`s could be used to probe the URL space of the local network's HTTP servers. Therefore, as a security precaution user agents do not fire the [error](https://developer.mozilla.org/en-US/docs/Web/API/HTMLElement/error_event) event on `<iframe>`s, and the [load](https://developer.mozilla.org/en-US/docs/Web/API/HTMLElement/load_event) event is always triggered even if the `<iframe>` content fails to load.

### Responsive `<iframe>` sizing

For security and privacy reasons, `<iframe>` elements do not by default expose any information to the parent document about the size of the content in the document they are embedding.

To enable responsive sizing of `<iframe>` elements based on their content, the [`<meta name="responsive-embedded-sizing">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/responsive-embedded-sizing) tag can be included in an embedded document to opt it in to sharing its size information with the parent document. The `frame-sizing` CSS property can then be set on the `<iframe>` to cause it to adopt the same horizontal or vertical size as the embedded document's actual content size. This ensures that `<iframe>` content fits seamlessly into its embedder, avoiding unnecessary scrollbars.

To resize the `<iframe>` dynamically as the embedded document changes layout size, you can call the `Window.requestResize()` method from the embedded document to make it report an updated size.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/iframe. Licence: CC BY-SA 2.5, code examples CC0.

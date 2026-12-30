# HTMLIFrameElement: Instance properties

_Inherits properties from its parent, `HTMLElement`_.

- `HTMLIFrameElement.align` (deprecated)
  - : A string that specifies the alignment of the frame with respect to the surrounding context.
- `HTMLIFrameElement.allow`
  - : A string that indicates the [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) specified for this `<iframe>`.
- `HTMLIFrameElement.allowFullscreen`
  - : A boolean value indicating whether the inline frame is willing to be placed into full screen mode. See [Using fullscreen mode](https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API) for details.
- `HTMLIFrameElement.allowPaymentRequest` (deprecated) (not standard)
  - : A boolean value indicating whether the [Payment Request API](https://developer.mozilla.org/en-US/docs/Web/API/Payment_Request_API) may be invoked inside a cross-origin iframe.
- `HTMLIFrameElement.browsingTopics` (not standard) (deprecated)
  - : A boolean property specifying that the selected topics for the current user should be sent with the request for the associated `<iframe>`'s source. This reflects the `browsingtopics` content attribute value.
- `HTMLIFrameElement.contentDocument` (read-only)
  - : Returns a `Document`, the active document in the inline frame's nested browsing context.
- `HTMLIFrameElement.contentWindow` (read-only)
  - : Returns a WindowProxy, the window proxy for the nested browsing context.
- `HTMLIFrameElement.credentialless` (experimental)
  - : A boolean value indicating whether the `<iframe>` is credentialless, meaning that its content is loaded in a new, ephemeral context. This context does not have access to the parent context's shared storage and credentials. In return, the `Cross-Origin-Embedder-Policy` (COEP) embedding rules can be lifted, so documents with COEP set can embed third-party documents that do not. See [IFrame credentialless](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/IFrame_credentialless) for a deeper explanation.
- `HTMLIFrameElement.csp` (experimental)
  - : Specifies the Content Security Policy that an embedded document must agree to enforce upon itself.
- `HTMLIFrameElement.featurePolicy` (read-only) (experimental) (not standard)
  - : Returns the `FeaturePolicy` interface which provides a simple API for introspecting the [Permissions Policies](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) applied to a specific document.
- `HTMLIFrameElement.frameBorder` (deprecated)
  - : A string that indicates whether to create borders between frames.
- `HTMLIFrameElement.height`
  - : A string that reflects the [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#height) HTML attribute, indicating the height of the frame.
- `HTMLIFrameElement.loading`
  - : A string providing a hint to the browser that the iframe should be loaded immediately (`eager`) or on an as-needed basis (`lazy`).
    This reflects the [`loading`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#loading) HTML attribute.
- `HTMLIFrameElement.longDesc` (deprecated)
  - : A string that contains the URI of a long description of the frame.
- `HTMLIFrameElement.marginHeight` (deprecated)
  - : A string being the height of the frame margin.
- `HTMLIFrameElement.marginWidth` (deprecated)
  - : A string being the width of the frame margin.
- `HTMLIFrameElement.name`
  - : A string that reflects the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#name) HTML attribute, containing a name by which to refer to the frame.
- `HTMLIFrameElement.privateToken` (experimental)
  - : A string representation of an options object representing a [private state token](https://developer.mozilla.org/en-US/docs/Web/API/Private_State_Token_API/Using) operation; this object has the same structure as the `RequestInit` dictionary's [`privateToken`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#privatetoken) property. Mirrors the content of the associated `<iframe>` element's [`privateToken`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#privatetoken) attribute.
- `HTMLIFrameElement.referrerPolicy`
  - : A string that reflects the [`referrerPolicy`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#referrerpolicy) HTML attribute indicating which referrer to use when fetching the linked resource.
- `HTMLIFrameElement.sandbox` (read-only)
  - : Returns a `DOMTokenList` that reflects the [`sandbox`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#sandbox) HTML attribute, indicating extra restrictions on the behavior of the nested content.
- `HTMLIFrameElement.scrolling` (deprecated)
  - : A string that indicates whether the browser should provide scrollbars for the frame.
- `HTMLIFrameElement.src`
  - : A string that reflects the [`src`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#src) HTML attribute, containing the address of the content to be embedded. Note that programmatically removing an `<iframe>`'s src attribute (e.g., via `Element.removeAttribute()`) causes `about:blank` to be loaded in the frame in Firefox (from version 65), Chromium-based browsers, and Safari/iOS.
- `HTMLIFrameElement.srcdoc`
  - : A `TrustedHTML` or string that represents the HTML document loaded into the frame.
- `HTMLIFrameElement.width`
  - : A string that reflects the [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#width) HTML attribute, indicating the width of the frame.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLIFrameElement. Licence: CC BY-SA 2.5, code examples CC0.

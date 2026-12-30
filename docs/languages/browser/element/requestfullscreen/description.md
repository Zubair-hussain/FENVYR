# Element: requestFullscreen() method: Description

The **`requestFullscreen()`** method issues an asynchronous request to display the element in fullscreen mode.

The method requires permission.

- If permission to enter fullscreen mode is granted, the returned `Promise` will resolve and the element will receive a `fullscreenchange` event to let it know that it's now in fullscreen mode.
- If permission is denied, the promise is rejected and the element receives a `fullscreenerror` event instead.

If the element has been detached from the original document, then the document receives these events instead.

### Compatible elements

An element that you wish to place into fullscreen mode has to meet a small number of simple requirements:

- It must be one of the standard HTML elements or `<svg>` or `<math>`.
- It is _not_ a `<dialog>` element.
- It must either be located within the top-level document or in an `<iframe>` which has the [`allowfullscreen`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#allowfullscreen) attribute applied to it.

Additionally, any set `Permissions-Policy` must allow the use of the `fullscreen` feature.

### Detecting fullscreen activation

You can determine whether or not your attempt to switch to fullscreen mode is successful by using the `Promise` returned by `requestFullscreen()`, as seen in the [examples](#examples) below.

To learn when other code has toggled fullscreen mode on and off, you should establish listeners for the `fullscreenchange` event on the `Document`.
It's also important to listen for `fullscreenchange` to be aware when, for example, the user manually toggles fullscreen mode, or when the user switches applications, causing your application to temporarily exit fullscreen mode.

### Keyboard locking

Keyboard locking allows a fullscreen application to intercept and handle some keys and key combinations that would otherwise be exclusively handled by the browser or the underlying OS.
This can improve the user experience for games, for example, by allowing the <kbd>Esc</kbd> key to be used as a menu key instead of exiting fullscreen mode.
It can also be useful for applications such as remote desktop control, where you want almost all key events to be forwarded to the remote computer.

The keyboard lock is activated by passing a keyboard lock mode value of `"browser"` to the [`options.keyboardLock`](#keyboardlock) parameter when activating fullscreen mode.
When keyboard lock is active in fullscreen mode the browser will redirect "many more" keyboard events to the application — the precise set of keys is browser dependent.
The web application should handle the event by first calling [`preventDefault()`](https://developer.mozilla.org/en-US/docs/Web/API/Event/preventDefault) to cancel its default action.
Some key combinations are used for system control or have privacy risks, and hence cannot be intercepted and disabled using this mechanism (for example, <kbd>Ctrl+Alt+Delete</kbd> on Windows).

Note that some browsers always disable the default action for the <kbd>Esc</kbd> key when in keyboard lock, so that pressing it doesn't automatically exit fullscreen mode.
However, as this is not guaranteed, you will still need to call `preventDefault()` to stop <kbd>Esc</kbd> key presses from exiting fullscreen mode.
More generally, you can't assume that the default action for any keyboard event is disabled by default.

Browsers are expected to provide an alternative mechanism for exiting fullscreen mode when keyboard lock is enabled.
Most browsers use the <kbd>Esc</kbd> key to exit normal fullscreen mode, and a long-press <kbd>Esc</kbd> key to exit keyboard lock.
The keyboard lock is disabled when the browser exits fullscreen mode.

### Security considerations

[Transient user activation](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/User_activation) is required.
The user has to interact with the page or a UI element in order for this feature to work.

Fullscreen mode is controlled by the [Permissions-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) directive `fullscreen`.

The default allowlist for `fullscreen` is `self`.
This allows fullscreen usage in same-origin nested frames but prevents them in third-party content.
Third-party usage can be enabled by the server first setting the `Permissions-Policy` header to grant permission to a particular third-party origin.

```http
Permissions-Policy: fullscreen=(self b.example.com)
```

Then the `allow="fullscreen"` attribute must be added to the frame container element for sources from that origin:

```html
<iframe src="https://b.example.com" allow="fullscreen"></iframe>
```

The [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API) `fullscreen` permission can be used to test whether access to use the mode is `granted`, `denied` or `prompt` (requires user acknowledgement of a prompt).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/requestFullscreen. Licence: CC BY-SA 2.5, code examples CC0.

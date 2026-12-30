# Element: requestFullscreen() method: Syntax

```js
requestFullscreen()
requestFullscreen(options)
```

### Parameters

- `options` (optional)
  - : An object that controls the behavior of the transition to fullscreen mode.
    The available options are:
    - `keyboardLock` (optional)
      - : Controls the selected keyboard lock mode.
        - `"none"`
          - : No keyboard lock is applied.
            This is the default mode.
        - `"browser"`
          - : Browser keyboard lock mode is applied.
            In this mode, the browser forwards keyboard events to the application that would normally be handled by browser or system code.
            Applications should intercept events for the keys and key combinations they want to use, and call [`preventDefault()`](https://developer.mozilla.org/en-US/docs/Web/API/Event/preventDefault) to cancel any default actions.

            Note that some browsers may disable the default action for some keys, such as the key that is normally used to exit fullscreen mode; this is not guaranteed, so you should always call `preventDefault()`.
            Browsers are also encouraged to provide a mechanism to exit fullscreen mode with keyboard lock.

            For more information see the [Keyboard locking](#keyboard_locking) section below.

    - `navigationUI` (optional)
      - : Controls whether or not to show navigation UI while the element is in fullscreen mode.
        The default value is `"auto"`, which indicates that the browser should decide what to do.
        - `"hide"`
          - : The browser's navigation interface will be hidden and the entire dimensions of the screen will be allocated to the display of the element.
        - `"show"`
          - : The browser will present page navigation controls and possibly other user interface; the dimensions of the element (and the perceived size of the screen) will be clamped to leave room for this user interface.
        - `"auto"`
          - : The browser will choose which of the above settings to apply.
            This is the default value.
    - `screen` (optional) (experimental)
      - : Specifies on which screen you want to put the element in fullscreen mode.
        This takes a `ScreenDetailed` object as a value, representing the chosen screen.

### Return value

A `Promise` which is resolved with a value of `undefined` when the transition to full screen is complete, or rejects with an exception.

### Exceptions

On error the returned `Promise` rejects with one of the following values:

- `TypeError`
  - : The `TypeError` exception may be delivered in any of the following situations:
    - The document containing the element isn't fully active; that is, it's not the current active document.
    - The element is not contained by a document.
    - The element is not permitted to use the `fullscreen` feature, either because of [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) configuration or other access control features.
    - The element and its document are the same node.
    - The element is a [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) that is already being shown via `HTMLElement.showPopover()`.

- `NotSupportedError` `DOMException`
  - : The passed `options.keyboardLock` parameter is not supported by the browser.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/requestFullscreen. Licence: CC BY-SA 2.5, code examples CC0.

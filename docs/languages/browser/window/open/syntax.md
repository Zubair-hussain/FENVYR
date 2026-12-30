# Window: open() method: Syntax

```js
open()
open(url)
open(url, target)
open(url, target, windowFeatures)
```

### Parameters

- `url` (optional)
  - : A string indicating the URL or path of the resource to be loaded. If an empty string (`""`) is specified or this parameter is omitted, a blank page is opened into the targeted browsing context.

- `target` (optional)
  - : A string, without whitespace, specifying the [name](https://developer.mozilla.org/en-US/docs/Web/API/Window/name) of the browsing context the resource is being loaded into. If the name doesn't identify an existing context, a new context is created and given the specified name. The special [`target` keywords](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#target), `_self`, `_blank` (default), `_parent`, `_top`, and `_unfencedTop` can also be used. `_unfencedTop` is only relevant to [fenced frames](https://developer.mozilla.org/en-US/docs/Web/API/Fenced_frame_API).

    This name can be used as the `target` attribute of [`<a>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#target) or [`<form>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#target) elements.

- `windowFeatures` (optional)
  - : A string containing a comma-separated list of window features in the form `name=value`. Boolean values can be set to true using one of: `name`, `name=yes`, `name=true`, or `name=n` where `n` is any non-zero integer. These features include options such as the window's default size and position, whether or not to open a minimal popup window, and so forth. The following options are supported:
    - `attributionsrc` (deprecated)
      - : Indicates that you want the browser to send an `Attribution-Reporting-Eligible` header along with the `open()` call. This call must be made with [transient activation](https://developer.mozilla.org/en-US/docs/Glossary/Transient_activation) (i.e., inside a user interaction event handle such as `click`), within five seconds of user interaction. On the server-side this is used to trigger sending an `Attribution-Reporting-Register-Source` header in the response to complete registration of an attribution source.

        In addition, the browser is also triggered to store the associated source data (as provided in the `Attribution-Reporting-Register-Source` response header) when the `open()` method completes.

        See the [Attribution Reporting API](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API) for more details.

        > [!NOTE]
        > `open()` calls cannot be used to register an attribution trigger.

    - `popup`
      - : By default, `window.open` opens the page in a new tab. If `popup` is set to true, it requests that a minimal popup window be used. The UI features included in the popup window will be automatically decided by the browser, generally including an address bar only. If `popup` is present and set to false, a new tab is still opened.

        There are a few legacy features, which used to control UI features of the opened window. In modern browsers, they only have the effect of requesting a popup. If `popup` is unspecified, and `windowFeatures` contains any features (including unrecognized ones) other than `noopener`, `noreferrer`, or `attributionsrc`, the window is also opened as a popup if any of the following conditions apply:
        - `location` and `toolbar` are both false or absent
        - `menubar` is false or absent
        - `resizable` is false
        - `scrollbars` is false or absent
        - `status` is false or absent

        Otherwise the window is opened as a tab.

    - `width` or `innerWidth`
      - : Specifies the width of the content area, including scrollbars. The minimum required value is 100.

    - `height` or `innerHeight`
      - : Specifies the height of the content area, including scrollbars. The minimum required value is 100.

    - `left` or `screenX`
      - : Specifies the distance in pixels from the left side of the work area as defined by the user's operating system where the new window will be generated.

    - `top` or `screenY`
      - : Specifies the distance in pixels from the top side of the work area as defined by the user's operating system where the new window will be generated.

    - `noopener`
      - : If this feature is set, the new window will not have access to the originating window via [`Window.opener`](https://developer.mozilla.org/en-US/docs/Web/API/Window/opener) and returns `null`.

        When `noopener` is used, non-empty target names, other than `_top`, `_self`, and `_parent`, are treated like `_blank` in terms of deciding whether to open a new browsing context.

    - `noreferrer`
      - : If this feature is set, the browser will omit the [`Referer`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Referer) header, as well as set `noopener` to true. See [`rel="noreferrer"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/noreferrer) for more information.

    A [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) value is treated the same as the empty string (`""`).

> [!NOTE]
> Requested position (`top`, `left`), and requested dimension (`width`, `height`) values in `windowFeatures` **will be corrected** if any of such requested value does not allow the entire browser popup to be rendered within the work area for applications of the user's operating system. In other words, no part of the new popup can be initially positioned offscreen.

### Return value

If the browser successfully opens the new browsing context, a [`WindowProxy`](https://developer.mozilla.org/en-US/docs/Glossary/WindowProxy) object is returned.
The returned reference can be used to access properties and methods of the new context as long as it complies with [the same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy) security requirements.

If the `Cross-Origin-Opener-Policy` HTTP header is being used, and the document policies are such that the document is opened in a new browsing context group, references to the opened window are severed and the returned object will indicate that the opened window is closed (`closed` is `true`).

`null` is returned if the browser fails to open the new browsing context, for example because it was blocked by a browser popup blocker.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/open. Licence: CC BY-SA 2.5, code examples CC0.

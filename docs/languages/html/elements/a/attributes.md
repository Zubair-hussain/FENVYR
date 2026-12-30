# `<a>` HTML anchor element: Attributes

This element's attributes include the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `attributionsrc` (deprecated) (not standard)
  - : Specifies that you want the browser to send an `Attribution-Reporting-Eligible` header. On the server-side this is used to trigger sending an `Attribution-Reporting-Register-Source` header in the response, to register a [navigation-based attribution source](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API/Registering_sources#navigation-based_attribution_sources).

    The browser stores the source data associated with the navigation-based attribution source (as provided in the `Attribution-Reporting-Register-Source` response header) when the user clicks the link. See the [Attribution Reporting API](https://developer.mozilla.org/en-US/docs/Web/API/Attribution_Reporting_API) for more details.

    There are two versions of this attribute that you can set:
    - Boolean, i.e., just the `attributionsrc` name. This specifies that you want the `Attribution-Reporting-Eligible` header sent to the same server as the `href` attribute points to. This is fine when you are handling the attribution source registration on the same server.
    - Value containing one or more URLs, for example:

      ```html
      attributionsrc="https://a.example/register-source
      https://b.example/register-source"
      ```

      This is useful in cases where the requested resource is not on a server you control, or you just want to handle registering the attribution source on a different server. In this case, you can specify one or more URLs as the value of `attributionsrc`. When the resource request occurs, the `Attribution-Reporting-Eligible` header will be sent to the URL(s) specified in `attributionsrc` in addition to the resource origin. These URLs can then respond with the `Attribution-Reporting-Register-Source` to complete registration.

      > [!NOTE]
      > Specifying multiple URLs means that multiple attribution sources can be registered on the same feature. You might for example have different campaigns that you are trying to measure the success of, which involve generating different reports on different data.

    `<a>` elements cannot be used as attribution triggers, only sources.

- `download`
  - : Causes the browser to treat the linked URL as a download. Can be used with or without a `filename` value:
    - Without a value, the browser will suggest a filename/extension, generated from various sources:
      - The `Content-Disposition` HTTP header
      - The final segment in the URL [path](https://developer.mozilla.org/en-US/docs/Web/API/URL/pathname)
      - The media type (from the `Content-Type` header, the start of a [`data:` URL](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data), or `Blob.type` for a [`blob:` URL](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob))

    - `filename`: defining a value suggests it as the filename. `/` and `\` characters are converted to underscores (`_`). Filesystems may forbid other characters in filenames, so browsers will adjust the suggested name if necessary. This adjustment happens when the download is triggered and is not observable via the `HTMLAnchorElement.download` property.

    > [!NOTE]
    >
    > - `download` only works for [same-origin URLs](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy), same-origin [`blob:`](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob), and [`data:`](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data) schemes. For other URLs, the `download` attribute is ignored and a normal navigation happens, although the target page may still use `Content-Disposition` to instruct a download.
    > - How browsers treat downloads varies by browser, user settings, and other factors. The user may be prompted before a download starts, or the file may be saved automatically, or it may open automatically, either in an external application or in the browser itself.
    > - The `download` attribute, when honored, overrides the `Content-Disposition: inline` behavior, but the `filename` parameter of `Content-Disposition` overrides the name in the `download` attribute.

- `href`
  - : The URL that the hyperlink points to. Links are not restricted to HTTP-based URLs — they can use any URL scheme supported by browsers:
    - Telephone numbers with `tel:` URLs
    - Email addresses with `mailto:` URLs
    - SMS text messages with `sms:` URLs
    - Executable code with [`javascript:` URLs](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/javascript)
    - While web browsers may not support other URL schemes, websites can with [`registerProtocolHandler()`](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/registerProtocolHandler)

    Moreover other URL features can locate specific parts of the resource, including:
    - Sections of a page with document fragments
    - Specific text portions with [text fragments](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Fragment/Text_fragments)
    - Pieces of media files with media fragments

- `hreflang`
  - : Hints at the human language of the linked URL. No built-in functionality. Allowed values are the same as [the global `lang` attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/lang).
- `interestfor` (experimental) (not standard)
  - : Defines the `<a>` element as an **interest invoker**. Its value is the `id` of the target element, which will be affected in some way (normally shown or hidden) when interest is shown or lost on the invoker element (for example, by hovering/unhovering or focusing/blurring it). See [Using interest invokers](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers) for more details and examples.
- `ping`
  - : A space-separated list of URLs. When the link is followed, the browser will send `POST` requests with the body `PING` to the URLs. Typically for tracking.
- `referrerpolicy`
  - : How much of the [referrer](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Referer) to send when fetching the linked resource.
    - `no-referrer`: The `Referer` header will not be sent.
    - `no-referrer-when-downgrade`: The `Referer` header will not be sent to origins without TLS (HTTPS).
    - `origin`: The sent referrer will be limited to the origin of the referring page: its [scheme](https://developer.mozilla.org/en-US/docs/Learn_web_development/Howto/Web_mechanics/What_is_a_URL), host, and port.
    - `origin-when-cross-origin`: The referrer sent to other origins will be limited to the scheme, the host, and the port. Navigations on the same origin will still include the path.
    - `same-origin`: A referrer will be sent for same origin, but cross-origin requests will contain no referrer information.
    - `strict-origin`: Only send the origin of the document as the referrer when the protocol security level stays the same (HTTPS→HTTPS), but don't send it to a less secure destination (HTTPS→HTTP).
    - `strict-origin-when-cross-origin` (default): Send a full URL when performing a same-origin request, only send the origin when the protocol security level stays the same (HTTPS→HTTPS), and send no header to a less secure destination (HTTPS→HTTP).
    - `unsafe-url`: The referrer will include the origin _and_ the path (but not the [fragment](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/hash), [password](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/password), or [username](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/username)). **This value is unsafe**, because it leaks origins and paths from TLS-protected resources to insecure origins.

- [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel)
  - : The relationship of the linked URL as space-separated link types.
- `target`
  - : Where to display the linked URL, as the name for a _browsing context_ (a tab, window, or `<iframe>`). The following keywords have special meanings for where to load the URL:
    - `_self`: The current browsing context. (Default)
    - `_blank`: Usually a new tab, but users can configure browsers to open a new window instead.
    - `_parent`: The parent browsing context of the current one. If no parent, behaves as `_self`.
    - `_top`: The topmost browsing context. To be specific, this means the "highest" context that's an ancestor of the current one. If no ancestors, behaves as `_self`.
    - `_unfencedTop`: Allows embedded [fenced frames](https://developer.mozilla.org/en-US/docs/Web/API/Fenced_frame_API) to navigate the top-level frame (i.e., traversing beyond the root of the fenced frame, unlike other reserved destinations). Note that the navigation will still succeed if this is used outside of a fenced frame context, but it will not act like a reserved keyword.

    > [!NOTE]
    > Setting `target="_blank"` on `<a>` elements implicitly provides the same `rel` behavior as setting [`rel="noopener"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/noopener) which does not set `window.opener`.

- `type`
  - : Hints at the linked URL's format with a MIME type. No built-in functionality.

### Deprecated attributes

- `charset` (deprecated)
  - : Hinted at the character encoding of the linked URL.

    > [!NOTE]
    > This attribute is deprecated and **should not be used by authors**. Use the HTTP `Content-Type` header on the linked URL.

- `coords` (deprecated)
  - : Used with [the `shape` attribute](#shape). A comma-separated list of coordinates.
- `name` (deprecated)
  - : Was required to define a possible target location in a page. In HTML 4.01, `id` and `name` could both be used on `<a>`, as long as they had identical values.

    > [!NOTE]
    > Use the global attribute [`id`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id) instead.

- `rev` (deprecated)
  - : Specified a reverse link; the opposite of [the `rel` attribute](#rel). Deprecated for being very confusing.
- `shape` (deprecated)
  - : The shape of the hyperlink's region in an image map.

    > [!NOTE]
    > Use the `<area>` element for image maps instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/a. Licence: CC BY-SA 2.5, code examples CC0.

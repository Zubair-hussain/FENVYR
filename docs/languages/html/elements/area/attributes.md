# `<area>` HTML image map area element: Attributes

This element's attributes include the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `alt`
  - : A text string alternative to display on browsers that do not display images.
    The text should be phrased so that it presents the user with the same kind of choice as the image would offer when displayed without the alternative text.
    This attribute is required only if the [`href`](#href) attribute is used.
- `coords`
  - : The `coords` attribute details the coordinates of the [`shape`](#shape) attribute in size, shape, and placement of an `<area>`.
    This attribute must not be used if `shape` is set to `default`.
    - `rect`: the value is `x1,y1,x2,y2`.
      The value specifies the coordinates of the top-left and bottom-right corner of the rectangle.
      For example, in `<area shape="rect" coords="0,0,253,27" href="#" target="_blank" alt="Mozilla">` the coordinates are `0,0` and `253,27`, indicating the top-left and bottom-right corners of the rectangle, respectively.
    - `circle`: the value is `x,y,radius`. Value specifies the coordinates of the circle center and the radius.
      For example: `<area shape="circle" coords="130,136,60" href="#" target="_blank" alt="MDN">`
    - `poly`: the value is `x1,y1,x2,y2,..,xn,yn`. Value specifies the coordinates of the edges of the polygon.
      If the first and last coordinate pairs are not the same, the browser will add the last coordinate pair to close the polygon

    The values are numbers of CSS pixels. Our [shape generator](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Shapes/Shape_generator) can help you generate the `coords` syntax by selecting points on an image you upload.

- `download`
  - : This attribute, if present, indicates that the linked resource is intended to be downloaded rather than displayed in the browser.
    See `<a>` for a full description of the [`download`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#download) attribute.
- `href`
  - : The hyperlink target for the area.
    Its value is a valid URL.
    This attribute may be omitted; if so, the `<area>` element does not represent a hyperlink.
- `hreflang` (experimental)
  - : The language of the linked resource, as a BCP 47 language tag.
    Browsers don't act on it, but scripts and other tools can read it to tell readers what language the linked resource is in.
    Set this attribute only if the [`href`](#href) attribute is also present.
- `interestfor` (experimental) (not standard)
  - : Defines the `<area>` element as an **interest invoker**. Its value is the `id` of the target element, which will be affected in some way (normally shown or hidden) when interest is shown or lost on the invoker element (for example, by hovering/unhovering or focusing/blurring it). See [Using interest invokers](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers) for more details and examples.
- `ping`
  - : Contains a space-separated list of URLs to which, when the hyperlink is followed, `POST` requests with the body `PING` will be sent by the browser (in the background).
    Typically used for tracking.
- `referrerpolicy`
  - : A string indicating which referrer to use when fetching the resource:
    - `no-referrer`: The `Referer` header will not be sent.
    - `no-referrer-when-downgrade`: The `Referer` header will not be sent to origins without TLS (HTTPS).
    - `origin`: The sent referrer will be limited to the origin of the referring page: its [scheme](https://developer.mozilla.org/en-US/docs/Learn_web_development/Howto/Web_mechanics/What_is_a_URL), host, and port.
    - `origin-when-cross-origin`: The referrer sent to other origins will be limited to the scheme, the host, and the port. Navigations on the same origin will still include the path.
    - `same-origin`: A referrer will be sent for same origin, but cross-origin requests will contain no referrer information.
    - `strict-origin`: Only send the origin of the document as the referrer when the protocol security level stays the same (HTTPS→HTTPS), but don't send it to a less secure destination (HTTPS→HTTP).
    - `strict-origin-when-cross-origin` (default): Send a full URL when performing a same-origin request, only send the origin when the protocol security level stays the same (HTTPS→HTTPS), and send no header to a less secure destination (HTTPS→HTTP).
    - `unsafe-url`: The referrer will include the origin _and_ the path (but not the [fragment](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/hash), [password](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/password), or [username](https://developer.mozilla.org/en-US/docs/Web/API/HTMLAnchorElement/username)).
      **This value is unsafe**, because it leaks origins and paths from TLS-protected resources to insecure origins.

- [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel)
  - : For anchors containing the [`href`](#href) attribute, this attribute specifies the relationship of the target object to the link object.
    The value is a space-separated list of link types.
    The values and their semantics will be registered by some authority that might have meaning to the document author.
    The default relationship, if no other is given, is void. Use this attribute only if the [`href`](#href) attribute is present.
- `shape`
  - : The shape of the associated hot spot. The specifications for HTML defines the values `rect`, which defines a rectangular region; `circle`, which defines a circular region; `poly`, which defines a polygon; and `default`, which indicates the entire region beyond any defined shapes.
- `target`
  - : A keyword or author-defined name of the browsing context to display the linked resource.
    The following keywords have special meanings:
    - `_self` (default): Show the resource in the current browsing context.
    - `_blank`: Show the resource in a new, unnamed browsing context.
    - `_parent`: Show the resource in the parent browsing context of the current one, if the current page is inside a frame.
      If there is no parent, acts the same as `_self`.
    - `_top`: Show the resource in the topmost browsing context (the browsing context that is an ancestor of the current one and has no parent).
      If there is no parent, acts the same as `_self`.

    Use this attribute only if the [`href`](#href) attribute is present.

    > [!NOTE]
    > Setting `target="_blank"` on `<area>` elements implicitly provides the same `rel` behavior as setting [`rel="noopener"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/noopener) which does not set `window.opener`. See [browser compatibility](#browser_compatibility) for support status.

- `type` (experimental)
  - : Hints at the linked URL's format with a MIME type, such as `application/pdf`.
    Browsers don't act on it, but scripts and other tools can read it to tell readers what kind of file the link opens.
    Set this attribute only if the [`href`](#href) attribute is also present.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/area. Licence: CC BY-SA 2.5, code examples CC0.

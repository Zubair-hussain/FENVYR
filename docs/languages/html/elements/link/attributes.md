# `<link>` HTML external resource link element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `as`
  - : This attribute is required when [`rel="preload"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/preload) has been set on the `<link>` element, optional when [`rel="modulepreload"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/modulepreload) has been set, and otherwise should not be used.
    It specifies the type of content being loaded by the `<link>`, which is necessary for request matching, application of correct [content security policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP), and setting of correct `Accept` request header.

    Furthermore, `rel="preload"` uses this as a signal for request prioritization.
    The table below lists the valid values for this attribute and the elements or resources they apply to.

    <table class="standard-table">
      <thead>
        <tr>
          <th scope="col"><code>As</code> value</th>
          <th scope="col"><code>Rel</code> value</th>
          <th scope="col">Applies To</th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <td>audioworklet</td>
          <td>modulepreload</td>
          <td><a href="/en-US/docs/Web/API/AudioWorklet">AudioWorklet</a> modules</td>
        </tr>
        <tr>
          <td>fetch</td>
          <td>preload</td>
          <td>
            <p>fetch, XHR</p>
            <div class="notecard note">
              <p>
                <strong>Note:</strong> This value also requires
                <code>&#x3C;link></code> to contain the crossorigin attribute, see <a href="/en-US/docs/Web/HTML/Reference/Attributes/rel/preload#cors-enabled_fetches">CORS-enabled fetches</a>.
              </p>
            </div>
          </td>
        </tr>
        <tr>
          <td>font</td>
          <td>preload</td>
          <td>
            <p>CSS @font-face</p>
            <div class="notecard note">
              <p>
                <strong>Note:</strong> This value also requires
                <code>&#x3C;link></code> to contain the crossorigin attribute, see <a href="/en-US/docs/Web/HTML/Reference/Attributes/rel/preload#cors-enabled_fetches">CORS-enabled fetches</a>.
              </p>
            </div>
          </td>
        </tr>
        <tr>
          <td>image</td>
          <td>preload</td>
          <td>
            <code>&#x3C;img></code> and <code>&#x3C;picture></code> elements with
            srcset or imageset attributes, SVG <code>&#x3C;image></code> elements,
            CSS <code>*-image</code> rules
          </td>
        </tr>
        <tr>
          <td>json</td>
          <td>modulepreload</td>
          <td>
            Supplementary JSON file
          </td>
        </tr>
        <tr>
          <td>paintworklet</td>
          <td>modulepreload</td>
          <td><a href="/en-US/docs/Web/API/PaintWorkletGlobalScope">PaintWorklet</a> modules</td>
        </tr>
        <tr>
          <td>script</td>
          <td>preload or modulepreload</td>
          <td>
            <code>&#x3C;script></code> elements, Worker <code>importScripts</code>, and <code>modulepreload</code> destinations.
          </td>
        </tr>
        <tr>
          <td>serviceworker</td>
          <td>modulepreload</td>
          <td><a href="/en-US/docs/Web/API/ServiceWorker">ServiceWorker</a> modules</td>
        </tr>
        <tr>
          <td>sharedworker</td>
          <td>modulepreload</td>
          <td><a href="/en-US/docs/Web/API/SharedWorker">SharedWorker</a></td>
        </tr>
        <tr>
          <td>style</td>
          <td>preload or modulepreload</td>
          <td>
            <code>&#x3C;link rel=stylesheet></code> elements, CSS
            <code>@import</code> and <code>modulepreload</code> destinations.
          </td>
        </tr>
        <tr>
          <td>text</td>
          <td>modulepreload</td>
          <td>Supplementary plain text file</td>
        </tr>
        <tr>
          <td>track</td>
          <td>preload</td>
          <td><code>&#x3C;track></code> elements (<a href="/en-US/docs/Web/API/WebVTT_API/Web_Video_Text_Tracks_Format">WebVTT</a>, MIME type <code>text/vtt</code>)</td>
        </tr>
        <tr>
          <td>worker</td>
          <td>modulepreload</td>
          <td><a href="/en-US/docs/Web/API/Worker">Worker</a> modules</td>
        </tr>
      </tbody>
    </table>

- `blocking`
  - : This attribute explicitly indicates that certain operations should be blocked until specific conditions are met. It must only be used when the `rel` attribute contains the `expect` or `stylesheet` keywords. With [`rel="expect"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#expect), it indicates that operations should be blocked until a specific DOM node has been parsed. With [`rel="stylesheet"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#stylesheet), it indicates that operations should be blocked until an external stylesheet and its critical subresources have been fetched and applied to the document. The operations that are to be blocked must be a space-separated list of blocking tokens listed below. Currently there is only one token:
    - `render`: The rendering of content on the screen is blocked.

    > [!NOTE]
    > Only `link` elements in the document's `<head>` can possibly block rendering. By default, a `link` element with `rel="stylesheet"` in the `<head>` blocks rendering when the browser discovers it during parsing. If such a `link` element is added dynamically via script, you must additionally set `blocking = "render"` for it to block rendering.

- [`crossorigin`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/crossorigin)
  - : This [enumerated](https://developer.mozilla.org/en-US/docs/Glossary/Enumerated) attribute indicates whether CORS must be used when fetching the resource.
    [CORS-enabled images](https://developer.mozilla.org/en-US/docs/Web/HTML/How_to/CORS_enabled_image) can be reused in the `<canvas>` element without being _tainted_.
    The allowed values are:
    - `anonymous`
      - : A cross-origin request (i.e., with an `Origin` HTTP header) is performed, but no credential is sent (i.e., no cookie, X.509 certificate, or HTTP Basic authentication).
        If the server does not give credentials to the origin site (by not setting the `Access-Control-Allow-Origin` HTTP header) the resource will be tainted and its usage restricted.
    - `use-credentials`
      - : A cross-origin request (i.e., with an `Origin` HTTP header) is performed along with a credential sent (i.e., a cookie, certificate, and/or HTTP Basic authentication is performed).
        If the server does not give credentials to the origin site (through `Access-Control-Allow-Credentials` HTTP header), the resource will be _tainted_ and its usage restricted.

    If the attribute is not present, the resource is fetched without a CORS request (i.e., without sending the `Origin` HTTP header), preventing its non-tainted usage. If invalid, it is handled as if the enumerated keyword **anonymous** was used.
    See [CORS settings attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/crossorigin) for additional information.

- `disabled`
  - : For `rel="stylesheet"` only, the `disabled` Boolean attribute indicates whether the described stylesheet should be loaded and applied to the document.
    If `disabled` is specified in the HTML when it is loaded, the stylesheet will not be loaded during page load.
    Instead, the stylesheet will be loaded on-demand, if and when the `disabled` attribute is changed to `false` or removed.

    Setting the `disabled` property in the DOM causes the stylesheet to be removed from the document's `Document.styleSheets` list.

- [`fetchpriority`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/fetchpriority)
  - : Provides a hint of the relative priority to use when fetching a resource of a particular type. Allowed values:
    - `high`
      - : Fetch the resource at a high priority relative to other resources of the same type.
    - `low`
      - : Fetch the resource at a low priority relative to other resources of the same type.
    - `auto`
      - : Don't set a preference for the fetch priority.
        This is the default.
        It is used if no value or an invalid value is set.
- `href`
  - : This attribute specifies the URL of the linked resource. A URL can be absolute or relative.
- `hreflang`
  - : This attribute indicates the language of the linked resource.
    It is purely advisory.
    Values should be valid BCP 47 language tags.
    Use this attribute only if the [`href`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#href) attribute is present.
- `imagesizes`
  - : For `rel="preload"` and `as="image"` only, the `imagesizes` attribute has similar syntax and semantics as the [`sizes`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#sizes) attribute that indicates to preload the appropriate resource used by an `img` element with corresponding values for its `srcset` and `sizes` attributes.
- `imagesrcset`
  - : For `rel="preload"` and `as="image"` only, the `imagesrcset` attribute has similar syntax and semantics as the [`srcset`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/img#srcset) attribute that indicates to preload the appropriate resource used by an `img` element with corresponding values for its `srcset` and `sizes` attributes.
- [`integrity`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/integrity)
  - : This attribute contains one or more hashes of the resource. It is used to ensure that the content of the resource is what the developer expects it to be, and has not been replaced with a malicious copy in a [supply chain attack](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/Supply_chain_attacks). The attribute must only be specified when the `rel` attribute is set to `stylesheet`, `preload`, or `modulepreload`.
    See [Subresource Integrity](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Subresource_Integrity).
- `media`
  - : This attribute specifies the media that the linked resource applies to. Its value must be a media type / [media query](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries).
    This attribute is mainly useful when linking to external stylesheets — it allows the user agent to pick the best adapted one for the device it runs on.

- `referrerpolicy`
  - : A string indicating which referrer to use when fetching the resource. For detailed explanations and examples of each policy, see the `Referrer-Policy` header documentation.
    - `no-referrer` means that the `Referer` header will not be sent.
    - `no-referrer-when-downgrade` means that no `Referer` header will be sent when navigating to an origin without TLS (HTTPS).
      This is a user agent's default behavior, if no policy is otherwise specified.
    - `origin` means that the referrer will be the origin of the page, which is roughly the scheme, the host, and the port.
    - `origin-when-cross-origin` means that navigating to other origins will be limited to the scheme, the host, and the port, while navigating on the same origin will include the referrer's path.
    - `same-origin` means that the referrer (origin, path, and query string) is sent for same-origin requests, but no referrer is sent for cross-origin requests.
    - `strict-origin` means that only the origin is sent when the protocol security level stays the same (HTTPS→HTTPS). No referrer is sent to less secure destinations (HTTPS→HTTP). This is important for HTTPS pages because it prevents leaking referrer information to insecure origins.
    - `strict-origin-when-cross-origin` means that the full referrer is sent for same-origin requests. For cross-origin requests, only the origin is sent when the protocol stays the same (HTTPS→HTTPS), and no referrer is sent when downgrading to HTTP. This is the default value, which balances functionality with privacy and security for HTTPS sites.
    - `unsafe-url` means that the referrer will include the origin and the path (but not the fragment, password, or username).
      This case is unsafe because it can leak origins and paths from TLS-protected resources to insecure origins.

- [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel)
  - : This attribute names a relationship of the linked document to the current document. The attribute must be a space-separated list of [link type values](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel).
- `sizes`
  - : This attribute defines the sizes of the icons for visual media contained in the resource.
    It must be present only if the [`rel`](#rel) contains a value of `icon` or a non-standard type such as Apple's `apple-touch-icon`.
    It may have the following values:
    - `any`, meaning that the icon can be scaled to any size as it is in a vector format, like `image/svg+xml`.
    - a white-space separated list of sizes, each in the format `<width in pixels>x<height in pixels>` or `<width in pixels>X<height in pixels>`. Each of these sizes must be contained in the resource.

    > [!NOTE]
    > Most icon formats are only able to store one single icon; therefore, most of the time, the [`sizes`](#sizes) attribute contains only one entry.
    > Microsoft's ICO format and Apple's ICNS format can store multiple icon sizes in a single file. ICO has better browser support, so you should use this format if cross-browser support is a concern.

- `title`
  - : The `title` attribute has special semantics on the `<link>` element.
    When used on a `<link rel="stylesheet">` it defines a [default or an alternate stylesheet](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/alternate_stylesheet).
- `type`
  - : This attribute is used to define the type of the content linked to.
    The value of the attribute should be a MIME type such as **text/html**, **text/css**, and so on.
    The common use of this attribute is to define the type of stylesheet being referenced (such as **text/css**), but given that CSS is the only stylesheet language used on the web, not only is it possible to omit the `type` attribute, but is actually now recommended practice.
    It is also used on `rel="preload"` link types, to make sure the browser only downloads file types that it supports.

### Non-standard attributes

- `target` (deprecated)
  - : Defines the frame or window name that has the defined linking relationship or that will show the rendering of any linked resource.

### Obsolete attributes

- `charset` (deprecated)
  - : This attribute defines the character encoding of the linked resource.
    The value is a space- and/or comma-delimited list of character sets as defined in .
    The default value is `iso-8859-1`.

    > [!NOTE]
    > To produce the same effect as this obsolete attribute, use the `Content-Type` HTTP header on the linked resource.

- `rev` (deprecated)
  - : The value of this attribute shows the relationship of the current document to the linked document, as defined by the [`href`](#href) attribute.
    The attribute thus defines the reverse relationship compared to the value of the `rel` attribute.
    [Link type values](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel) for the attribute are similar to the possible values for [`rel`](#rel).

    > [!NOTE]
    > Instead of `rev`, you should use the [`rel`](#rel) attribute with the opposite [link type value](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel).
    > For example, to establish the reverse link for `made`, specify `author`. Also, this attribute doesn't stand for "revision" and must not be used with a version number, even though many sites misuse it in this way.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/link. Licence: CC BY-SA 2.5, code examples CC0.

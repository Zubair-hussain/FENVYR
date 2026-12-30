# `crossorigin` HTML attribute

The **`crossorigin`** attribute, valid on the `<audio>`, `<img>`, `<link>`, `<script>`, and `<video>` elements, provides support for [CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS), defining how the element handles cross-origin requests, thereby enabling the configuration of the CORS requests for the element's fetched data. Depending on the element, the attribute can be a CORS settings attribute.

The `crossorigin` content attribute on media elements is a CORS settings attribute.

These attributes are [enumerated](https://developer.mozilla.org/en-US/docs/Glossary/Enumerated), and have the following possible values:

- `anonymous`
  - : Request uses CORS headers ([`mode`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#mode) is set to `cors`) and [`credentials`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#credentials) is set to `'same-origin'`, meaning that credentials such as cookies, client-side TLS certificates, and HTTP authentication headers are only included if the destination has the same origin.
- `use-credentials`
  - : Request uses CORS headers ([`mode`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#mode) is set to `cors`) and [`credentials`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#credentials) is set to `'include'`, so credentials are always included, even for cross-origin requests.
- `""`
  - : Setting the attribute name to an empty value, like `crossorigin` or `crossorigin=""`, is the same as `anonymous`. Invalid values are also treated as the empty string.

By default (that is, when the attribute is not specified), resources are generally fetched without CORS, except [module scripts](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script/type#module) which always use CORS so only `crossorigin="use-credentials"` has an effect. The user agent will not ask for permission for full access to the resource and in the case of a cross-origin request, certain limitations will be applied based on the type of element concerned:

<table class="no-markdown">
  <tbody>
    <tr>
      <td class="header">Element</td>
      <td class="header">Restrictions</td>
    </tr>
    <tr>
      <td><code>img</code>, <code>audio</code>, <code>video</code></td>
      <td>
        When resource is placed in `<canvas>`, element is marked as <a href="/en-US/docs/Web/HTML/How_to/CORS_enabled_image#security_and_tainted_canvases"><em>tainted</em></a>.
      </td>
    </tr>
    <tr>
      <td><code>script</code></td>
      <td>
        Access to error logging via `window.onerror` will be limited.
      </td>
    </tr>
    <tr>
      <td><code>link</code></td>
      <td>
        Request with no appropriate <code>crossorigin</code> header may be discarded.
      </td>
    </tr>
  </tbody>
</table>

> [!NOTE]
> The `crossorigin` attribute is not supported for [`rel="icon"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#icon) in Chromium-based browsers. See the [open Chromium issue](https://crbug.com/1121645).

## Examples

### `crossorigin` with the `<script>` element

You can use the following `<script>` element to tell a browser to execute the `https://example.com/example-framework.js` script without sending user-credentials.

```html
<script
  src="https://example.com/example-framework.js"
  crossorigin="anonymous"></script>
```

### Web manifest with credentials

The `use-credentials` value must be used when fetching a [manifest](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest) that requires credentials, even if the file is from the same origin.

```html
<link rel="manifest" href="/app.webmanifest" crossorigin="use-credentials" />
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Attributes/crossorigin. Licence: CC BY-SA 2.5, code examples CC0.

# `<install>` HTML install element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `manifest` (experimental)
  - : A string equal to a URL pointing to the [web app manifest](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest) of the PWA to be installed. If this is omitted, the browser will attempt to install the current document as a PWA.

- `manifestId` (experimental)
  - : A string equal to a URL representing the ID of the PWA to be installed. This can be omitted if the `manifest` attribute is also omitted, or if `manifest` is included and the referenced manifest contains an [`id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id) field.

    If the `manifestId` attribute is included without the `manifest` attribute, installation will fail.

You can specify absolute or relative URLs for `manifest` and `manifestId` values, but note that the values they represent are always absolute: If a relative URL is specified, it is resolved against the current document's base URL.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/install. Licence: CC BY-SA 2.5, code examples CC0.

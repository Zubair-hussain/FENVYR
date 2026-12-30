# Speculation Rules API: HTTP headers

- `Content-Security-Policy` `'inline-speculation-rules'` value (experimental)
  - : Used to opt-in to allowing usage of `<script type="speculationrules">` to define speculation rules on the document being fetched.
- `Clear-Site-Data` `'prefetchCache'` and `'prerenderCache'` values (experimental)
  - : Use to clear speculations. For example, when state changes that renders the speculations stale.
- `Speculation-Rules` (experimental)
  - : Provides a list of URLs pointing to text resources containing speculation rule JSON definitions. When the response is an HTML document, these rules will be added to the document's speculation rule set.
- `Supports-Loading-Mode` (experimental)
  - : Set by a navigation target to opt-in to using various higher-risk loading modes. For example, cross-origin, same-site prerendering requires a `Supports-Loading-Mode` value of `credentialed-prerender`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Speculation_Rules_API. Licence: CC BY-SA 2.5, code examples CC0.

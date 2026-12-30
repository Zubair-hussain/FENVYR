# URL Pattern API: Inheritance from a base URL

Both the match patterns defined in `URLPattern` and the test URLs used in `URLPattern.test()` and `URLPattern.exec()` allow the inputs to be specified with an optional base URL (this base URL is a separate parameter when specifying the URL as a string, and a separate property when specifying the URL as an object).

If a base URL is defined then URL-parts _may_ be inherited from the base URL and used to set parts of the pattern or test URL.
URL resolution is much the same as you would expect when resolving a `URL` that is specified with a base URL.

The `username` and `password` are never inherited from the base URL.

Only URL parts that are "more specific" than the most-specific part defined in the input will be inherited from the base URL.
The following lists show the order of specificity:

- `protocol` (most specific), `hostname`, `port`, `pathname`, `search`, `hash`
- `protocol`, `hostname`, `port`, `username`, `password`

What this means, for example, is that if the `protocol` is specified in the input URL, then nothing is more specific, so nothing will be inherited from the base URL.
However if the `pathname` part is specified in the input, the `protocol`, `hostname` and `port` may be inherited from the base URL, but the `search` and `hash` will not.

Note that URL components that are not specified in the string/input object or inherited from the base URL will default to the wildcard value (`"*"`) for a `URLPattern` and to the empty string (`""`) for a test URL.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URL_Pattern_API. Licence: CC BY-SA 2.5, code examples CC0.

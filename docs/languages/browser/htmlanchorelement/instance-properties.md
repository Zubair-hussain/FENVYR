# HTMLAnchorElement: Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLAnchorElement.attributionSourceId`
  - : A non-negative integer representing the attribution source identifier used for [Private Click Measurement](https://privacycg.github.io/private-click-measurement/). Valid values are from `0` to `255`.
- `HTMLAnchorElement.attributionSrc`  (deprecated) (not standard)
  - : Gets and sets the [`attributionsrc`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#attributionsrc) attribute on an `<a>` element programmatically, reflecting the value of that attribute. `attributionsrc` specifies that you want the browser to send an `Attribution-Reporting-Eligible` header. On the server-side this is used to trigger sending an `Attribution-Reporting-Register-Source` header in the response, to register a navigation-based attribution source.
- `HTMLAnchorElement.download`
  - : A string indicating that the linked resource is intended to be downloaded rather than displayed in the browser. The value represents the proposed name of the file. If the name is not a valid filename of the underlying OS, the browser will adapt it.
- `HTMLAnchorElement.hash`
  - : A string representing the fragment identifier, including the leading hash mark (`#`), if any, in the referenced URL.
- `HTMLAnchorElement.host`
  - : A string representing the hostname and port (if it's not the default port) in the referenced URL.
- `HTMLAnchorElement.hostname`
  - : A string representing the hostname in the referenced URL.
- `HTMLAnchorElement.href`
  - : A string that is the result of parsing the [`href`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#href) HTML attribute relative to the document, containing a valid URL of a linked resource.
- `HTMLAnchorElement.hreflang`
  - : A string that reflects the [`hreflang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#hreflang) HTML attribute, indicating the language of the linked resource.
- `HTMLAnchorElement.interestForElement` (experimental) (not standard)
  - : Gets or sets the target element of an interest invoker, in cases where the associated `<a>` element is specified as an [interest invoker](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers#creating_an_interest_invoker).
- `HTMLAnchorElement.origin` (read-only)
  - : Returns a string containing the origin of the URL, that is its scheme, its domain and its port.
- `HTMLAnchorElement.password`
  - : A string containing the password specified before the domain name.
- `HTMLAnchorElement.pathname`
  - : A string containing an initial `/` followed by the path of the URL, not including the query string or fragment.
- `HTMLAnchorElement.ping`
  - : A space-separated list of URLs. When the link is followed, the browser will send `POST` requests with the body PING to the URLs.
- `HTMLAnchorElement.port`
  - : A string representing the port component, if any, of the referenced URL.
- `HTMLAnchorElement.protocol`
  - : A string representing the protocol component, including trailing colon (`:`), of the referenced URL.
- `HTMLAnchorElement.referrerPolicy`
  - : A string that reflects the [`referrerpolicy`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#referrerpolicy) HTML attribute indicating which referrer to use.
- `HTMLAnchorElement.rel`
  - : A string that reflects the [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#rel) HTML attribute, specifying the relationship of the target object to the linked object.
- `HTMLAnchorElement.relList` (read-only)
  - : Returns a `DOMTokenList` that reflects the [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#rel) HTML attribute, as a list of tokens.
- `HTMLAnchorElement.search`
  - : A string representing the search element, including leading question mark (`?`), if any, of the referenced URL.
- `HTMLAnchorElement.target`
  - : A string that reflects the [`target`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#target) HTML attribute, indicating where to display the linked resource.
- `HTMLAnchorElement.text`
  - : A string being a synonym for the `Node.textContent` property.
- `HTMLAnchorElement.type`
  - : A string that reflects the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#type) HTML attribute, indicating the MIME type of the linked resource.
- `HTMLAnchorElement.username`
  - : A string containing the username specified before the domain name.

### Obsolete properties

- `HTMLAnchorElement.charset` (deprecated)
  - : A string representing the character encoding of the linked resource.
- `HTMLAnchorElement.coords` (deprecated)
  - : A string representing a comma-separated list of coordinates.
- `HTMLAnchorElement.name` (deprecated)
  - : A string representing the anchor name.
- `HTMLAnchorElement.rev` (deprecated)
  - : A string representing that the [`rev`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a#rev) HTML attribute, specifying the relationship of the link object to the target object.
- `HTMLAnchorElement.shape` (deprecated)
  - : A string representing the shape of the active area.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLAnchorElement. Licence: CC BY-SA 2.5, code examples CC0.

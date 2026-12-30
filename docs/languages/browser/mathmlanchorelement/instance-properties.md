# MathMLAnchorElement: Instance properties

_Inherits properties from its parent, `MathMLElement`._

- `MathMLAnchorElement.download` (experimental) (not standard)
  - : A string indicating that the linked resource is intended to be downloaded rather than displayed in the browser.
- `MathMLAnchorElement.hash` (experimental)
  - : A string representing the fragment identifier, including the leading hash mark (`#`), if any, in the referenced URL.
- `MathMLAnchorElement.host` (experimental)
  - : A string representing the hostname and port (if it's not the default port) in the referenced URL.
- `MathMLAnchorElement.hostname` (experimental)
  - : A string representing the hostname in the referenced URL.
- `MathMLAnchorElement.href` (experimental)
  - : A string that is the result of parsing the element's [`href`](https://developer.mozilla.org/en-US/docs/Web/MathML/Reference/Element/a#href) attribute relative to the document, containing a valid URL of a linked resource.
- `MathMLAnchorElement.hreflang` (experimental)
  - : A string that reflects the element's [`hreflang`](https://developer.mozilla.org/en-US/docs/Web/MathML/Reference/Element/a#hreflang) attribute, indicating the language of the linked resource.
- `MathMLAnchorElement.origin` (read-only) (experimental)
  - : Returns a string containing the origin of the URL, that is its scheme, its domain and its port.
- `MathMLAnchorElement.password` (experimental)
  - : A string containing the password specified before the domain name.
- `MathMLAnchorElement.pathname` (experimental)
  - : A string containing an initial `/` followed by the path of the URL, not including the query string or fragment.
- `MathMLAnchorElement.ping` (experimental) (not standard)
  - : A space-separated list of URLs. When the link is followed, the browser will send `POST` requests with the body `PING` to the URLs.
- `MathMLAnchorElement.port` (experimental)
  - : A string representing the port component, if any, of the referenced URL.
- `MathMLAnchorElement.protocol` (experimental)
  - : A string representing the protocol component, including trailing colon (`:`), of the referenced URL.
- `MathMLAnchorElement.referrerPolicy` (experimental) (not standard)
  - : A string defining how much of the [referrer](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Referer) to send when following the link, and under what circumstances.
- `MathMLAnchorElement.rel` (experimental) (not standard)
  - : A space-separated list of link types indicating the relationship between the resource represented by the link and the current document.
- `MathMLAnchorElement.relList` (read-only) (experimental) (not standard)
  - : A live `DOMTokenList` object containing the set of link types indicating the relationship between the resource represented by the link and the current document.
- `MathMLAnchorElement.search` (experimental)
  - : A string representing the search element, including leading question mark (`?`), if any, of the referenced URL.
- `MathMLAnchorElement.target` (experimental)
  - : A string that reflects the element's [`target`](https://developer.mozilla.org/en-US/docs/Web/MathML/Reference/Element/a#target) attribute, indicating where to display the linked resource.
- `MathMLAnchorElement.type` (experimental)
  - : A string that reflects the element's [`type`](https://developer.mozilla.org/en-US/docs/Web/MathML/Reference/Element/a#type) attribute, indicating the MIME type of the linked resource.
- `MathMLAnchorElement.username` (experimental)
  - : A string containing the username specified before the domain name.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MathMLAnchorElement. Licence: CC BY-SA 2.5, code examples CC0.

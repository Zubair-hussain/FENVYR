# HTMLAreaElement

The **`HTMLAreaElement`** interface provides special properties and methods (beyond those of the regular object `HTMLElement` interface it also has available to it by inheritance) for manipulating the layout and presentation of `<area>` elements.

## Instance properties

_Inherits properties from its parent `HTMLElement`._

- `HTMLAreaElement.alt`
  - : A string that reflects the [`alt`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#alt) HTML attribute, containing alternative text for the element.
- `HTMLAreaElement.coords`
  - : A string that reflects the [`coords`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#coords) HTML attribute, containing coordinates to define the hot-spot region.
- `HTMLAreaElement.download`
  - : A string indicating that the linked resource is intended to be downloaded rather than displayed in the browser. The value represent the proposed name of the file. If the name is not a valid filename of the underlying OS, browser will adjust it accordingly.
- `HTMLAreaElement.hash`
  - : A string containing the fragment identifier (including the leading hash mark (#)), if any, in the referenced URL.
- `HTMLAreaElement.host`
  - : A string containing the hostname and port (if it's not the default port) in the referenced URL.
- `HTMLAreaElement.hostname`
  - : A string containing the hostname in the referenced URL.
- `HTMLAreaElement.href`
  - : A string that reflects the [`href`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#href) HTML attribute, containing a valid URL of a linked resource.
- `HTMLAreaElement.hreflang` (experimental)
  - : A string that reflects the [`hreflang`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#hreflang) HTML attribute, indicating the language of the linked resource.
- `HTMLAreaElement.interestForElement` (experimental) (not standard)
  - : Gets or sets the target element of an interest invoker, in cases where the associated `<area>` element is specified as an [interest invoker](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers#creating_an_interest_invoker).
- `HTMLAreaElement.noHref` (deprecated)
  - : A boolean flag indicating if the area is inactive (`true`) or active (`false`).
- `HTMLAreaElement.origin` (read-only)
  - : Returns a string containing the origin of the URL, that is its scheme, its domain and its port.
- `HTMLAreaElement.password`
  - : A string containing the password specified before the domain name.
- `HTMLAreaElement.pathname`
  - : A string containing the path name component, if any, of the referenced URL.
- `HTMLAreaElement.ping`
  - : A space-separated list of URLs. When the link is followed, the browser will send `POST` requests with the body PING to the URLs.
- `HTMLAreaElement.port`
  - : A string containing the port component, if any, of the referenced URL.
- `HTMLAreaElement.protocol`
  - : A string containing the protocol component (including trailing colon `':'`), of the referenced URL.
- `HTMLAreaElement.referrerPolicy`
  - : A string that reflects the [`referrerpolicy`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#referrerpolicy) HTML attribute indicating which referrer to use when fetching the linked resource.
- `HTMLAreaElement.rel`
  - : A string that reflects the [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#rel) HTML attribute, indicating relationships of the current document to the linked resource.
- `HTMLAreaElement.relList` (read-only)
  - : Returns a `DOMTokenList` that reflects the [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#rel) HTML attribute, indicating relationships of the current document to the linked resource, as a list of tokens.
- `HTMLAreaElement.search`
  - : A string containing the search element (including leading question mark `'?'`), if any, of the referenced URL.
- `HTMLAreaElement.shape`
  - : A string that reflects the [`shape`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#shape) HTML attribute, indicating the shape of the hot-spot, limited to known values.
- `HTMLAreaElement.target`
  - : A string that reflects the [`target`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#target) HTML attribute, indicating the browsing context in which to open the linked resource.
- `HTMLAreaElement.type` (experimental)
  - : A string that reflects the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/area#type) HTML attribute, indicating the MIME type of the linked resource.
- `HTMLAreaElement.username`
  - : A string containing the username specified before the domain name.

## Instance methods

_Inherits methods from its parent, `HTMLElement`._

- `HTMLAreaElement.toString()`
  - : Returns a string containing the whole URL. It is a synonym for `HTMLAreaElement.href`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLAreaElement. Licence: CC BY-SA 2.5, code examples CC0.

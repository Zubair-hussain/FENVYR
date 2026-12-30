# `<object>` HTML external object element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `archive` (deprecated)
  - : A space-separated list of URIs for archives of resources for the object.
- `border` (deprecated)
  - : The width of a border around the control, in pixels.
- `classid` (deprecated)
  - : The URI of the object's implementation. It can be used together with, or in place of, the **data** attribute.
- `codebase` (deprecated)
  - : The base path used to resolve relative URIs specified by **classid**, **data**, or **archive**. If not specified, the default is the base URI of the current document.
- `codetype` (deprecated)
  - : The content type of the data specified by **classid**.
- `data`
  - : The address of the resource as a valid URL. At least one of **data** and **type** must be defined.
- `declare` (deprecated)
  - : The presence of this Boolean attribute makes this element a declaration only. The object must be instantiated by a subsequent `<object>` element. Repeat the `<object>` element completely each time the resource is reused.
- [`form`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/form)
  - : The form element, if any, that the object element is associated with (its _form owner_). The value of the attribute must be an ID of a `<form>` element in the same document.
- `height`
  - : The height of the displayed resource, as in `&lt;integer&gt;` in CSS pixels.
- `name`
  - : The name of valid browsing context (HTML5), or the name of the control (HTML 4). The name becomes a property of the `Window` and `Document` objects, containing a reference to the embedded window or the element itself.
- `standby` (deprecated)
  - : A message that the browser can show while loading the object's implementation and data.
- `type`
  - : The [content type](https://developer.mozilla.org/en-US/docs/Glossary/MIME_type) of the resource specified by **data**. At least one of **data** and **type** must be defined.
- `usemap` (deprecated)
  - : A hash-name reference to a `<map>` element; that is a '#' followed by the value of a [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/map#name) of a map element.
- `width`
  - : The width of the display resource, as in `&lt;integer&gt;` in CSS pixels.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/object. Licence: CC BY-SA 2.5, code examples CC0.

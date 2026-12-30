# HTMLObjectElement

The **`HTMLObjectElement`** interface provides special properties and methods (beyond those on the `HTMLElement` interface it also has available to it by inheritance) for manipulating the layout and presentation of `<object>` element, representing external resources.

## Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLObjectElement.align` (deprecated)
  - : A string representing an enumerated property indicating alignment of the element's contents with respect to the surrounding context. The possible values are `"left"`, `"right"`, `"justify"`, and `"center"`.
- `HTMLObjectElement.archive` (deprecated)
  - : A string that reflects the [`archive`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#archive) HTML attribute, containing a list of archives for resources for this object.
- `HTMLObjectElement.border` (deprecated)
  - : A string that reflects the [`border`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#border) HTML attribute, specifying the width of a border around the object.
- `HTMLObjectElement.code` (deprecated)
  - : A string representing the name of an applet class file, containing either the applet's subclass, or the path to get to the class, including the class file itself.
- `HTMLObjectElement.codeBase` (deprecated)
  - : A string that reflects the [`codebase`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#codebase) HTML attribute, specifying the base path to use to resolve relative URIs.
- `HTMLObjectElement.codeType` (deprecated)
  - : A string that reflects the [`codetype`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#codetype) HTML attribute, specifying the content type of the data.
- `HTMLObjectElement.contentDocument` (read-only)
  - : Returns a `Document` representing the active document of the object element's nested browsing context, if any; otherwise `null`.
- `HTMLObjectElement.contentWindow` (read-only)
  - : Returns a WindowProxy representing the window proxy of the object element's nested browsing context, if any; otherwise `null`.
- `HTMLObjectElement.data`
  - : Returns a string that reflects the [`data`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#data) HTML attribute, specifying the address of a resource's data.
- `HTMLObjectElement.declare` (deprecated)
  - : A boolean value that reflects the [`declare`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#declare) HTML attribute, indicating that this is a declaration, not an instantiation, of the object.
- `HTMLObjectElement.form` (read-only)
  - : Returns a `HTMLFormElement` representing the object element's form owner, or null if there isn't one.
- `HTMLObjectElement.height`
  - : Returns a string that reflects the [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#height) HTML attribute, specifying the displayed height of the resource in CSS pixels.
- `HTMLObjectElement.hspace` (deprecated)
  - : A `long` representing the horizontal space in pixels around the control.
- `HTMLObjectElement.name`
  - : Returns a string that reflects the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#name) HTML attribute, specifying the name of the browsing context.
- `HTMLObjectElement.standby` (deprecated)
  - : A string that reflects the [`standby`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#standby) HTML attribute, specifying a message to display while the object loads.
- `HTMLObjectElement.type`
  - : A string that reflects the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#type) HTML attribute, specifying the MIME type of the resource.
- `HTMLObjectElement.useMap` (deprecated)
  - : A string that reflects the [`usemap`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#usemap) HTML attribute, specifying a `<map>` element to use.
- `HTMLObjectElement.validationMessage` (read-only)
  - : Returns a string representing a localized message that describes the validation constraints that the control does not satisfy (if any). This is the empty string if the control is not a candidate for constraint validation (`willValidate` is `false`), or it satisfies its constraints.
- `HTMLObjectElement.validity` (read-only)
  - : Returns a `ValidityState` with the validity states that this element is in.
- `HTMLObjectElement.vspace` (deprecated)
  - : A `long` representing the horizontal space in pixels around the control.
- `HTMLObjectElement.width`
  - : A string that reflects the [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#width) HTML attribute, specifying the displayed width of the resource in CSS pixels.
- `HTMLObjectElement.willValidate` (read-only)
  - : Returns a boolean value that indicates whether the element is a candidate for constraint validation. Always `false` for `HTMLObjectElement` objects.

## Instance methods

_Inherits methods from its parent, `HTMLElement`._

- `HTMLObjectElement.checkValidity()`
  - : Always returns `true` because `<object>` elements are never candidates for constraint validation.
- `HTMLObjectElement.getSVGDocument()`
  - : Returns the embedded SVG as a `Document`.
- `HTMLObjectElement.reportValidity()`
  - : Always returns `true` because `<object>` elements are never candidates for constraint validation.
- `HTMLObjectElement.setCustomValidity()`
  - : Sets a custom validity message for the element. If this message is not the empty string, then the element is suffering from a custom validity error, and does not validate.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLObjectElement. Licence: CC BY-SA 2.5, code examples CC0.

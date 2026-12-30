# SVGElement

All of the SVG DOM interfaces that correspond directly to elements in the SVG language derive from the `SVGElement` interface.

## Instance properties

_Also inherits properties from the `Element` interface._

- `SVGElement.attributeStyleMap` (read-only)
  - : A `StylePropertyMap` representing the declarations of the element's `style` attribute.
- `SVGElement.autofocus`
  - : Whether the control should be focused when the page loads, or when a `<dialog>` or [popover](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) become shown.
- `SVGElement.className` (deprecated) (read-only)
  - : An `SVGAnimatedString` that reflects the value of the `class` attribute on the given element, or the empty string if `class` is not present. This attribute is deprecated and may be removed in a future version of this specification. Authors are advised to use `Element.classList` instead.
- `SVGElement.dataset` (read-only)
  - : A `DOMStringMap` object which provides a list of key/value pairs of named data attributes which correspond to [custom data attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/How_to/Use_data_attributes) attached to the element. These can also be defined in SVG using attributes of the form `data-*`, where `*` is the key name for the pair. This works just like HTML's `HTMLElement.dataset` property and HTML's [`data-*`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/data-*) global attribute.
- `SVGElement.nonce`
  - : Returns the cryptographic number used once that is used by Content Security Policy to determine whether a given fetch will be allowed to proceed.
- `SVGElement.ownerSVGElement` (read-only)
  - : An `SVGSVGElement` referring to the nearest ancestor `<svg>` element. `null` if the given element is the outermost `<svg>` element.
- `SVGElement.style`
  - : A `CSSStyleDeclaration` representing the declarations of the element's `style` attribute.
- `SVGElement.tabIndex`
  - : The position of the element in the tabbing order.
- `SVGElement.viewportElement` (read-only)
  - : The `SVGElement` which established the current viewport. Often the nearest ancestor `<svg>` element. `null` if the given element is the outermost `<svg>` element.

## Instance methods

_This interface also inherits methods from `Element`._

- `SVGElement.blur()`
  - : Removes keyboard focus from the currently focused element.
- `SVGElement.focus()`
  - : Makes the element the current keyboard focus.

## Events

Listen to these events using [`addEventListener()`](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener) or by assigning an event listener to the equivalent `on...` handler property.

- [`error`](https://developer.mozilla.org/en-US/docs/Web/API/SVGElement/error_event)
  - : Fired when an SVG element does not load properly or when an error occurs during script execution.
- [`load`](https://developer.mozilla.org/en-US/docs/Web/API/SVGElement/load_event)
  - : Fires on an `SVGElement` when it is loaded in the browser.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGElement. Licence: CC BY-SA 2.5, code examples CC0.

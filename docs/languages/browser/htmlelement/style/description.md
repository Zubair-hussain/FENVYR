# HTMLElement: style property: Description

The values of the inline styles set in the element's [`style`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/style) attribute are reflected by corresponding properties of the returned `CSSStyleProperties` object.

> [!NOTE]
> `CSSStyleProperties` has dash-named and corresponding camel-case named properties for **all** [CSS properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties) supported by the browser (not just those with inline styles).
> Properties that don't have a corresponding inline style are set to `""`.

Shorthand CSS properties of the element are expanded to their corresponding long-form properties.
For example, an element with style `"border-top: 1px solid black"` would be represented in the returned object by properties with the names `border-top` and `borderTop`, and the corresponding longhand properties `border-top-color` and `borderTopColor`, `border-top-style` and `borderTopStyle`, and `border-top-width` and `borderTopWidth`.

To add specific styles to an element without altering other style values, it is generally preferable to set individual properties on the `CSSStyleProperties` object.
For example, you can write `element.style.backgroundColor = "red"`.
A style declaration is reset by setting it to `null` or an empty string, e.g., `element.style.color = null`.

The `style` property has the same priority in the CSS cascade as an inline style declaration set via the `style` attribute.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement/style. Licence: CC BY-SA 2.5, code examples CC0.

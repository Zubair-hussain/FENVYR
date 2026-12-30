# Window: getComputedStyle() method: Description

The method returns a live read-only `CSSStyleProperties` object containing the [resolved values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#resolved_value) of all CSS properties of an element, after applying active stylesheets and resolving any computation those values may contain.

The returned object can be used to inspect the element's styles — including those set inline, using a `<style>` element, or via an external stylesheet.
Since the object is read-only, you can't use it to set an element's styles.
However, because it is "live", if you update the element styles using another API (such as `HTMLElement.style`), the returned object will be updated with the corresponding resolved value.

The distinction that the object contains [resolved values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#resolved_value) is important.
For most properties, in particular those that don't depend on layout, such as `display`, `font-size`, or `line-height`, the resolved value is the computed value.
For properties that depend on layout, the used value may differ slightly from the computed value, and this is what is returned as the resolved value.
For an animating property value, it will be the computed value at the current point in the animation.

The returned object has dash-named and corresponding camel-case named properties for **all** [CSS properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties) supported by the browser, including both [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) and longhand properties.

Shorthand CSS properties of the element are expanded to their corresponding long-form properties.
For example, an element with style `"border-top: 1px solid black"` would be represented in the returned object by properties with the names `border-top` and `borderTop`, and the corresponding longhand properties `border-top-color` and `borderTopColor`, `border-top-style` and `borderTopStyle`, and `border-top-width` and `borderTopWidth`.

Note that the returned object is the same type as the object returned from the element's `style` property.
However, the `element.style` object can also be used to **set** styles on that element, and returns just the inline styles or those set via JavaScript.

### Color values

For compatibility reasons, serialized color values specified using the traditional sRGB color space are expressed as `rgb()` colors if the alpha channel value is exactly `1`, and `rgba()` colors otherwise.
The legacy syntax with commas is used, with commas as separators (for example `rgb(255, 0, 0)`).

For other color spaces the values are serialized using the corresponding functional expressions: `lab()`, `lch()` `oklab()`, `oklch()`, `color()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/getComputedStyle. Licence: CC BY-SA 2.5, code examples CC0.

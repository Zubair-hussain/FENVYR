# CSS property value processing: Property values

Every style applied to an element or pseudo-element is based on a single CSS property declaration. Each CSS property has only one value. The value that is applied is determined by the [cascaded values](#cascaded_value) of all the declarations of that property that apply to that element or pseudo-element, with the single value applied coming from the property declaration that ranks highest in the [cascade sorting order](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#cascading_order) based on the [cascade algorithm](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction).

When there are multiple [declared values](#declared_value), with multiple declarations, providing the same or different property values for the same element, each property value must still come from a single property name-value pair as only a single value is applied from each property, even if the value is a comma-separated list of values.

To determine which [declared value](#declared_value) is applied, the user agent gathers and processes all the styles from different sources, such as inline styles, and internal and external stylesheets.

The [cascade](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction) determines which value should be applied when multiple conflicting styles target the same element. The [cascade algorithm](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#cascading_order) defines how user agents combine property values originating from different sources, scopes, and/or [layers](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#cascade_layers). When a selector matches an element, the property's [declared value](#declared_value) from the [origin](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#origin_types) with the highest precedence gets applied, even if a selector from a lower precedence [origin](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#origin_types) or [layers](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#cascade_layers) has greater [specificity](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Specificity).

Certain properties inherit values from their parent elements unless explicitly overridden. [Inheritance](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance) may occur when no style information exists for a specific property on an element. If the property is inherited, the value is set to the [computed value](#computed_value) of the parent element. If the property is not inherited, its value is set to the [initial value](#initial_value) for that element.

After applying the [cascading](#cascading) rules and defaulting values step by step, the browser ensures the visual presentation matches the processed CSS.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Cascade/Property_value_processing. Licence: CC BY-SA 2.5, code examples CC0.

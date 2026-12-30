# `initial` CSS keyword

The **`initial`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) keyword applies the [initial (or default) value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#initial_value) of a property to an element. It can be applied to any CSS property, including the CSS shorthand property `all`. With `all` set to `initial`, all CSS properties can be restored to their respective initial values in one go instead of restoring each one separately.

On [inherited properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance#inherited_properties), the initial value may be unexpected. You should consider using the `inherit`, `unset`, `revert`, `revert-layer`, or `revert-rule` keywords instead.

## Examples

### Basic usage

In this example, we use the `initial` keyword to reset an element's `color` and `font-size` property values.

#### HTML

```html
<p>
  This text is red and large.
  <em
    >This text is in the initial color (typically black) and initial size
    (typically 16px).</em
  >
  This is red and large again.
</p>
```

#### CSS

We set `color` and `font-size` on the `<p>` element, then set those properties to `initial` on the `<em>` element to reset them.

```css
p {
  color: red;
  font-size: 2rem;
}

em {
  color: initial;
  font-size: initial;
}
```

#### Result

With the `initial` keyword in this example, the `color` and `font-size` values on the `em` element are restored to the initial values for [`color`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/color#formal_definition) and [`font-size`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-size#formal_definition), respectively.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/initial. Licence: CC BY-SA 2.5, code examples CC0.

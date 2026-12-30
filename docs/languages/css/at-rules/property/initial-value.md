# `initial-value` CSS at-rule descriptor

The **`initial-value`** descriptor of the `@property` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) specifies the initial value for the registered [CSS custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*).
It is a required descriptor unless the `syntax` descriptor value is the universal syntax (`*`).
If required but missing or invalid, the entire `@property` rule is invalid and ignored.

## Syntax

```css
/* Set initial color value */
initial-value: rebeccapurple;

/* Set initial length value */
initial-value: 16px;
```

### Values

A value that matches the type specified in the `syntax` descriptor.
For example, if `syntax` is `<color>`, then the `initial-value` must be a valid `color` value.

If the value of the `syntax` descriptor is not the universal syntax definition, the `initial-value` descriptor has to be a computationally independent value. This means the value can be converted into a computed value without depending on other values, except for "global" definitions independent of CSS. For example, `10px` is computationally independent—it doesn't change when converted to a computed value. `2in` is also valid, because `1in` is always equivalent to `96px`. However, `3em` is not valid, because the value of an `em` is dependent on the parent's `font-size`.

## Formal definition

## Formal syntax

## Examples

### Setting an initial value for a custom property

This example shows how to define a custom property `--my-color` with an initial color value of `#c0ffee`. This initial value will be used when the property is not inherited (`inherits: false`) and no other value is set on the element.

```css
@property --my-color {
  syntax: "<color>";
  inherits: false;
  initial-value: #c0ffee;
}
```

Using [JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript) `CSS.registerProperty()`:

```js
window.CSS.registerProperty({
  name: "--my-color",
  syntax: "<color>",
  inherits: false,
  initialValue: "#c0ffee",
});
```

### Setting an initial value using `random()`

In this example, the `random()` CSS function is set to choose a random angle between `-12deg` and `12deg`. Without a [`fixed <number>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/random-key#fixed_number) or `dashed-ident`, the `random()` CSS function defaults to [`auto`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/random-key#the_auto_keyword), which is equivalent to specifying `element-scoped property-index-scoped`. This means that `random()` wouldn't be computationally independent.

```html
<div></div>
```

```css
div {
  width: 100px;
  aspect-ratio: 1 / 1;
  margin: 10px;
  background-color: tomato;
}
```

```css
@property --my-angle {
  syntax: "<angle>";
  inherits: false;
  initial-value: random(--my-key, -12deg, 12deg);
}
div {
  rotate: var(--my-angle);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@property/initial-value. Licence: CC BY-SA 2.5, code examples CC0.

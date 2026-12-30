# `inherits` CSS at-rule descriptor

The **`inherits`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) descriptor of the `@property` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) controls whether or not the registered [CSS custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*) inherits by default.
It is a required descriptor; if missing or invalid, the entire `@property` rule is invalid and ignored.

## Syntax

```css
/* Custom property does not inherit values */
inherits: false;

/* Custom property inherits values */
inherits: true;
```

### Values

- `true`
  - : The property inherits by default.
- `false`
  - : The property does not inherit by default.

## Formal definition

## Formal syntax

## Examples

### Setting inheritance behavior of a custom property

This example shows how to define a custom property `--my-color` that does not inherit its value from its parent elements:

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

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@property/inherits. Licence: CC BY-SA 2.5, code examples CC0.

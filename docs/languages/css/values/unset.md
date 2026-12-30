# `unset` CSS keyword

The **`unset`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) keyword resets a property to its inherited value if the property naturally inherits from its parent, and to its [initial value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#initial_value) if not. In other words, it behaves like the `inherit` keyword in the first case, when the property is an [inherited property](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance#inherited_properties), and like the `initial` keyword in the second case, when the property is a [non-inherited property](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance#non-inherited_properties).

**`unset`** can be applied to any CSS property, including the CSS shorthand property `all`.

## Examples

### Color

[`color`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/color#formal_definition) is an inherited property.

#### HTML

```html
<p>This text is red.</p>
<div class="foo">
  <p>This text is also red.</p>
</div>
<div class="bar">
  <p>This text is green (default inherited value).</p>
</div>
```

#### CSS

```css
.foo {
  color: blue;
}

.bar {
  color: green;
}

p {
  color: red;
}

.bar p {
  color: unset;
}
```

#### Result

### Border

[`border`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/border#formal_definition) is a non-inherited property.

#### HTML

```html
<p>This text has a red border.</p>
<div>
  <p>This text has a red border.</p>
</div>
<div class="bar">
  <p>This text has a black border (initial default, not inherited).</p>
</div>
```

#### CSS

```css
div {
  border: 1px solid green;
}

p {
  border: 1px solid red;
}

.bar p {
  border-color: unset;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/unset. Licence: CC BY-SA 2.5, code examples CC0.

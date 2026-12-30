# `var()` CSS function

The **`var()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) can be used to insert the value of a [custom property](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*) (sometimes called a "CSS variable") instead of any part of a value of another property.

The `var()` function cannot be used in property names, selectors or anything else besides property values. (Doing so usually produces invalid syntax, or else a value whose meaning has no connection to the variable.)

```css
border-color: var(--color-a);
```

```css
border-color: var(--color-b);
```

```css
border-color: var(--color-c);
```

```html
<section class="default-example" id="default-example">
  <div id="example-element">
    Three color options have been set on the :root use these to change the
    border color.
  </div>
</section>
```

```css
:root {
  --color-a: pink;
  --color-b: green;
  --color-c: rebeccapurple;
}

#example-element {
  border: 10px solid black;
  padding: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/var. Licence: CC BY-SA 2.5, code examples CC0.

# `calc()` CSS function

The **`calc()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) lets you perform calculations when specifying CSS property values. It can be used with `&lt;length&gt;`, `&lt;frequency&gt;`, `angle`, `&lt;time&gt;`, `&lt;percentage&gt;`, `&lt;number&gt;`, `&lt;integer&gt;`, and `&lt;color-function&gt;` values.

```css
width: calc(10px + 100px);
```

```css
width: calc(100% - 30px);
```

```css
width: calc(2em * 5);
```

```css
width: calc(var(--variable-width) + 20px);
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">Change my width.</div>
</section>
```

```css
:root {
  --variable-width: 100px;
}

#example-element {
  border: 10px solid black;
  padding: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/calc. Licence: CC BY-SA 2.5, code examples CC0.

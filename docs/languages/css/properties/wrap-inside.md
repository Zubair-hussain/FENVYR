# `wrap-inside` CSS property

> This is experimental.

The **`wrap-inside`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies whether line breaks are allowed inside an inline box, or should be avoided if possible.

```css
wrap-inside: auto;
```

```css
wrap-inside: avoid;
```

```html
<section id="default-example">
  <p>
    The conference takes place on
    <span id="example-element">Saturday 14 November</span> in the main hall.
  </p>
</section>
```

```css
p {
  border: 2px dashed #999999;
  font-size: 1.5rem;
  text-align: left;
  width: 20ch;
}

#example-element {
  background-color: rgba(255, 193, 7, 0.3);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/wrap-inside. Licence: CC BY-SA 2.5, code examples CC0.

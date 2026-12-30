# `appearance` CSS property

The **`appearance`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies the rendered appearance of replaced UI widget elements such as form controls. Most commonly, such elements are given native, platform-specific styling based on the operating system's theme, or a primitive appearance with styles that can be overridden using CSS.

```css
appearance: auto;
```

```css
appearance: none;
```

```css
appearance: textfield;
```

```html
<section id="default-example">
  <div class="background" id="example-element">
    <input type="search" value="search" aria-label="unlabeled search" />
    <input type="checkbox" aria-label="unlabeled checkbox" />
    <input type="radio" aria-label="unlabeled radio button" />
    <button>Button</button>
  </div>
</section>
```

```css
input,
button {
  appearance: inherit;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/appearance. Licence: CC BY-SA 2.5, code examples CC0.

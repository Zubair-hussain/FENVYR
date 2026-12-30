# `text-emphasis-position` CSS property

The **`text-emphasis-position`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets where emphasis marks are drawn. Similar to the text rendered by the [`<ruby>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/ruby) HTML element, if there isn't enough room for emphasis marks, the line height is increased.

```css
text-emphasis-position: auto;
```

```css
text-emphasis-position: over right;
```

```css
text-emphasis-position: under right;
```

```css
text-emphasis-position: auto;
writing-mode: vertical-rl;
```

```css
text-emphasis-position: over left;
writing-mode: vertical-rl;
```

```css
text-emphasis-position: over right;
writing-mode: vertical-rl;
```

```html
<section id="default-example">
  <p>
    I'd far rather be
    <span class="transition-all" id="example-element">happy than right</span>
    any day.
  </p>
</section>
```

```css
p {
  font: 1.5em sans-serif;
}

#example-element {
  text-emphasis: filled double-circle #ffb703;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-emphasis-position. Licence: CC BY-SA 2.5, code examples CC0.

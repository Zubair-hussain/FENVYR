# `mix-blend-mode` CSS property

The **`mix-blend-mode`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets how an element's content should blend with its _backdrop_ — the content rendered behind the element within the same [stacking context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_context).

> [!NOTE]
> This property blends the element with content _behind_ it in the stacking context.
> To blend an element's own background layers with each other, use `background-blend-mode` instead.

```css
mix-blend-mode: normal;
```

```css
mix-blend-mode: multiply;
```

```css
mix-blend-mode: hard-light;
```

```css
mix-blend-mode: difference;
```

```html
<section class="default-example" id="default-example">
  <div class="example-container">
    <img
      id="example-element"
      src="/shared-assets/images/examples/firefox-logo.svg"
      width="200" />
  </div>
</section>
```

```css
.example-container {
  background-color: sandybrown;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mix-blend-mode. Licence: CC BY-SA 2.5, code examples CC0.

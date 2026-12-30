# `transform` CSS property

The **`transform`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property lets you rotate, scale, skew, or translate an element.
It modifies the coordinate space of the CSS [visual formatting model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Visual_formatting_model).

If the property has a value different from `none`, a [stacking context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Positioned_layout/Stacking_context) will be created.
In that case, the element will act as a [containing block](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Containing_block) for any `position: fixed;` or `position: absolute;` elements that it contains.

You can also use the individual transform properties: `translate`, `rotate`, and `scale`. These properties are applied in the order: `translate`, `rotate`, `scale`, and finally `transform`.

> [!WARNING]
> Only transformable elements can be `transform`ed.
> That is, all elements whose layout is governed by the CSS box model except for: [non-replaced inline boxes](https://developer.mozilla.org/en-US/docs/Glossary/Inline-level_content), [table-column boxes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/col), and [table-column-group boxes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/colgroup).

```css
transform: matrix(1, 2, 3, 4, 5, 6);
```

```css
transform: translate(120px, 50%);
```

```css
transform: scale(2, 0.5);
```

```css
transform: rotate(0.5turn);
```

```css
transform: skew(30deg, 20deg);
```

```css
transform: scale(0.5) translate(-100%, -100%);
```

```html
<section id="default-example">
  <img
    class="transition-all"
    id="example-element"
    src="/shared-assets/images/examples/firefox-logo.svg"
    width="200" />
</section>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/transform. Licence: CC BY-SA 2.5, code examples CC0.

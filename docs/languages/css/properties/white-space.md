# `white-space` CSS property

The **`white-space`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property sets how white space inside an element is handled.

```css
white-space: normal;
```

```css
white-space: pre;
```

```css
white-space: pre-wrap;
```

```css
white-space: pre-line;
```

```css
white-space: wrap;
```

```css
white-space: collapse;
```

```css
white-space: preserve nowrap;
```

<!-- cSpell:ignore stept -->

```html
<section class="default-example" id="default-example">
  <div id="example-element">
    <p>
      But ere she from the church-door stepped She smiled and told us why: 'It
      was a wicked woman's curse,' Quoth she, 'and what care I?' She smiled, and
      smiled, and passed it off Ere from the door she stept—
    </p>
  </div>
</section>
```

```css
#example-element {
  width: 16rem;
}

#example-element p {
  border: 1px solid #c5c5c5;
  padding: 0.75rem;
  text-align: left;
}
```

The property specifies two things:

- Whether and how white space is [collapsed](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Text/Whitespace#collapsing_and_transformation).
- Whether and how lines wrap.

> [!NOTE]
> To make words break _within themselves_, use `overflow-wrap`, `word-break`, or `hyphens` instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/white-space. Licence: CC BY-SA 2.5, code examples CC0.

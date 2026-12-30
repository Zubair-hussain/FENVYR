# `<center>` HTML centered text element

The **`<center>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element is a [block-level element](https://developer.mozilla.org/en-US/docs/Glossary/Block-level_content) that displays its block-level or inline contents centered horizontally within its containing element. The container is usually, but isn't required to be, `<body>`.

This tag has been deprecated in HTML 4 (and XHTML 1) in favor of the [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) `text-align` property, which can be applied to the `<div>` element or to an individual `<p>`. For centering blocks, use other CSS properties like `margin-left` and `margin-right` and set them to `auto` (or set `margin` to `0 auto`).

## DOM interface

This element implements the `HTMLElement` interface.

## Example 1

```html
<center>
  This text will be centered.
  <p>So will this paragraph.</p>
</center>
```

### Result

## Example 2 (CSS alternative)

```html
<div class="center">
  This text will be centered.
  <p>So will this paragraph.</p>
</div>
```

```css
.center {
  text-align: center;
}
```

### Result

## Example 3 (CSS alternative)

```html
<p class="center">
  This line will be centered.<br />
  And so will this line.
</p>
```

```css
.center {
  text-align: center;
}
```

### Result

> [!NOTE]
> Applying `text-align: center` to a `<div>` or `<p>` element centers the _contents_ of those elements while leaving their overall dimensions unchanged.

<!-- ## Technical summary -->

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/center. Licence: CC BY-SA 2.5, code examples CC0.

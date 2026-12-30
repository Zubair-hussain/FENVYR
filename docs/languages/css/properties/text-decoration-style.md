# `text-decoration-style` CSS property

The **`text-decoration-style`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets the style of the lines specified by `text-decoration-line`. The style applies to all lines that are set with `text-decoration-line`.

```css
text-decoration-style: solid;
```

```css
text-decoration-style: double;
```

```css
text-decoration-style: dotted;
```

```css
text-decoration-style: dashed;
```

```css
text-decoration-style: wavy;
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
  text-decoration-line: underline;
}
```

If the specified decoration has a specific semantic meaning, like a line-through line meaning that some text has been deleted, authors are encouraged to denote this meaning using an HTML tag, like `<del>` or `<s>`. As browsers can disable styling in some cases, the semantic meaning won't disappear in such a situation.

When setting multiple line-decoration properties at once, it may be more convenient to use the `text-decoration` shorthand property instead.

## Syntax

```css
/* Keyword values */
text-decoration-style: solid;
text-decoration-style: double;
text-decoration-style: dotted;
text-decoration-style: dashed;
text-decoration-style: wavy;

/* Global values */
text-decoration-style: inherit;
text-decoration-style: initial;
text-decoration-style: revert;
text-decoration-style: revert-layer;
text-decoration-style: unset;
```

### Values

- solid
  - : Draws a single line.
- double
  - : Draws a double line.
- dotted
  - : Draws a dotted line.
- dashed
  - : Draws a dashed line.
- wavy
  - : Draws a wavy line.
- \-moz-none
  - : Draws no line. Use `text-decoration-line: none` instead.

## Formal definition

## Formal syntax

## Examples

### Setting a wavy underline

The following creates a red wavy underline:

#### HTML

```html
<p class="wavy">This text has a wavy red line beneath it.</p>
```

#### CSS

```css
.wavy {
  text-decoration-line: underline;
  text-decoration-style: wavy;
  text-decoration-color: red;
}
```

#### Results

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/text-decoration-style. Licence: CC BY-SA 2.5, code examples CC0.

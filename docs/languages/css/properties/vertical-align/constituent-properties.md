# `vertical-align` CSS property: Constituent properties

This property is a shorthand for the following CSS properties:

- `alignment-baseline`
- `baseline-source`
- `baseline-shift`

```css
vertical-align: baseline;
```

```css
vertical-align: top;
```

```css
vertical-align: middle;
```

```css
vertical-align: bottom;
```

```css
vertical-align: sub;
```

```css
vertical-align: text-top;
```

```html
<section class="default-example" id="default-example">
  <p>
    Align the star:
    <img id="example-element" src="/shared-assets/images/examples/star2.png" />
  </p>
</section>
```

```css
#default-example > p {
  line-height: 3em;
  font-family: monospace;
  font-size: 1.2em;
  text-decoration: underline overline;
}
```

The `vertical-align` property can be used in two contexts:

- To vertically align an inline-level element's box inside its containing line box. For example, it could be used to [vertically position an image in a line of text](#vertical_alignment_in_a_line_box).
- To vertically align [the content of a cell in a table](#vertical_alignment_in_a_table_cell).

Use this shorthand (`vertical-align`) instead of its corresponding longhand properties, unless you need to cascade them independently or (on SVG elements) to support legacy SVG implementations.

Note that `vertical-align` only applies to inline, inline-block and table-cell elements: you can't use it to vertically align [block-level elements](https://developer.mozilla.org/en-US/docs/Glossary/Block-level_content).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/vertical-align. Licence: CC BY-SA 2.5, code examples CC0.

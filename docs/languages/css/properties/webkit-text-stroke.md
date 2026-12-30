# `-webkit-text-stroke` CSS property

The **`-webkit-text-stroke`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property specifies the [width](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length) and [color](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value) of strokes for text characters.

## Constituent properties

This property is a shorthand for the following CSS properties:

- `-webkit-text-stroke-color`
- `-webkit-text-stroke-width`

## Syntax

```css
/* Width and color values */
-webkit-text-stroke: 4px navy;

/* Global values */
-webkit-text-stroke: inherit;
-webkit-text-stroke: initial;
-webkit-text-stroke: revert;
-webkit-text-stroke: revert-layer;
-webkit-text-stroke: unset;
```

### Values

This property is specified as two space-separated values:

- `&lt;length&gt;`
  - : The width of the stroke.
- `&lt;color&gt;`
  - : The color of the stroke.

## Formal definition

## Formal syntax

## Examples

### Adding a red text stroke

#### HTML

```html
<p id="example">The stroke of this text is red.</p>
```

#### CSS

```css
#example {
  font-size: 3em;
  margin: 0;
  -webkit-text-stroke: 2px red;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/-webkit-text-stroke. Licence: CC BY-SA 2.5, code examples CC0.

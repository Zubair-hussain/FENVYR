# `corner-start-start-shape` CSS property

The **`corner-start-start-shape`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies the shape of a box's block-start and inline-start corner, within its `border-radius` area.

For a full description of corner shape behavior and multiple examples, see the `corner-shape` shorthand property page.

## Syntax

```css
/* Keyword values */
corner-start-start-shape: notch;
corner-start-start-shape: squircle;

/* superellipse() function values */
corner-start-start-shape: superellipse(3);
corner-start-start-shape: superellipse(-1.5);

/* Global values */
corner-start-start-shape: inherit;
corner-start-start-shape: initial;
corner-start-start-shape: revert;
corner-start-start-shape: revert-layer;
corner-start-start-shape: unset;
```

### Values

The `corner-start-start-shape` property is specified using a `&lt;corner-shape-value>` value.

## Formal definition

## Formal syntax

## Examples

You can find other related examples on the `corner-shape` reference page.

### Basic `corner-start-start-shape` usage

#### HTML

The markup for this example contains a single `<div>` element.

```html
<div></div>
```

#### CSS

We give the box some basic styles, which we've hidden for brevity. We also apply a `box-shadow`, a `border-radius` of `40% 10px 10px`, and a `corner-start-start-shape` of `scoop`.

```css
body {
  font-family: "Helvetica", "Arial", sans-serif;
  width: 240px;
  margin: 20px auto;
}

div {
  width: 100%;
  height: 180px;
  display: flex;
  justify-content: center;
  align-items: center;
  background-color: goldenrod;
  background-image: linear-gradient(
    to bottom,
    rgb(255 255 255 / 0),
    rgb(255 255 255 / 0.5)
  );
}
```

```css
div {
  box-shadow: 1px 1px 3px gray;
  border-radius: 40% 10px 10px;
  corner-start-start-shape: scoop;
}
```

#### Result

The rendered result looks like this:

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/corner-start-start-shape. Licence: CC BY-SA 2.5, code examples CC0.

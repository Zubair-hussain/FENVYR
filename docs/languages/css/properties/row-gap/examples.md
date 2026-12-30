# `row-gap` CSS property: Examples

### Flex layout

This example demonstrates using the `row-gap` property to create horizontal space between adjacent rows of flex items. It also demonstrates how the `row-gap` size is not affected by the size of the row rule.

#### HTML

We include six items in a container element:

```html
<div id="flexbox">
  <div></div>
  <div></div>
  <div></div>
  <div></div>
  <div></div>
  <div></div>
</div>
```

#### CSS

We set the `display` to `flex`, set the `flex-flow` to `row wrap` to create a flex container with rows of flex items that flow onto new lines as needed, and limit the `width` to `300px`. We also add a `row-rule`, which will draw a 30px-wide, dashed, magenta line in the middle of the gap.

The `row-gap` value is set as `20px` on the flex container to create a `20px` gap between the adjacent flex rows.

We also set a background color on the flex items, with most being semi-opaque, to demonstrate how the rule is visible under the flex items when it is wider than the gap.

```css
#flexbox {
  display: flex;
  flex-flow: row wrap;
  width: 300px;
  row-rule: 30px dashed magenta;

  row-gap: 20px;
}

#flexbox > div {
  border: 1px solid green;
  background-color: #00ff0033;
  flex: 1 1 100px;
  height: 50px;
}
#flexbox > div:nth-of-type(3n-1) {
  background-color: lime;
}
```

#### Result

To set vertical space between flex items, specify a non-zero value for the `column-gap` property, optionally setting both `row-gap` and `column-gap` by using the `gap` shorthand.

### Grid layout

This example demonstrates using the `row-gap` property with a `<percentage>` value in a grid layout.

#### HTML

We include five items in a container element:

```html
<div id="grid">
  <div></div>
  <div></div>
  <div></div>
  <div></div>
  <div></div>
</div>
```

#### CSS

We set the `display` property to `grid`, the `height` to `240px`, the `width` to `350px` and `grid-template-rows` to `repeat(3, 1fr)` to create a 350px-wide grid container with three columns and as many rows as needed. Each row is `100px` tall, as defined by the `grid-template-rows` property.

The `row-gap` is set to `5%`. The container height is `240px`. The `5%` value creates a row gap that is `12px` tall, leaving `216px` for three rows of grid items, meaning each row is `72px` tall.

```css
#grid {
  display: grid;
  height: 240px;
  width: 350px;
  grid-template-rows: repeat(3, 1fr);
  grid-template-columns: 150px 1fr;

  row-gap: 5%;
}
```

```css
body {
  padding: 1em;
}

#grid > div {
  outline: 1px solid green;
  background-color: lime;
}
@layer no-support {
  @supports not (row-gap: 5%) {
    body::before {
      content: "Your browser doesn't support percent values";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
    }
  }
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/row-gap. Licence: CC BY-SA 2.5, code examples CC0.

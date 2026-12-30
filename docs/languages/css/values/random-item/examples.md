# `random-item()` CSS function: Examples

### Choosing a random color for each element

In this example, each card is given a random background color from a list of colors.

#### HTML

```html
<ul>
  <li>Apples</li>
  <li>Bananas</li>
  <li>Cherries</li>
  <li>Dates</li>
  <li>Elderberries</li>
  <li>Figs</li>
</ul>
```

#### CSS

The `auto` keyword makes each `<li>` element choose its own color.

```css
ul {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0;
  list-style: none;
}

li {
  padding: 1rem;
  font-size: 1.25rem;
  background-color: random-item(auto, lightpink, khaki, lightgreen, lightblue);
}
```

```css
@layer no-support {
  @supports not (color: random-item(auto, red, blue)) {
    body::before {
      content: "Your browser doesn't support the random-item() function";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
      margin-bottom: 1rem;
    }
  }
}
```

#### Result

Each card has one of the four background colors. Reload the page to see a different combination.

### Matching random choices across properties

This example shows how to use `<random-key>` across multiple `random-item()` functions to create themes with matching background and border colors, randomly applied to a series of cards.

#### HTML

```html
<ul>
  <li>Apples</li>
  <li>Bananas</li>
  <li>Cherries</li>
  <li>Dates</li>
  <li>Elderberries</li>
  <li>Figs</li>
</ul>
```

#### CSS

Both `random-item()` functions use the same `<random-key>`, `--theme element-scoped`. The `--theme` name makes the two properties share a random base value, and `element-scoped` gives each element its own random base value. Because both `random-item()` functions have the same number of items, the background color and border color are always chosen from the same position in their lists. If the lists had different numbers of items, the chosen positions wouldn't always match.

```css
ul {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0;
  list-style: none;
}

li {
  padding: 1rem;
  font-size: 1.25rem;
  border: 4px solid;
  background-color: random-item(
    --theme element-scoped,
    lightpink,
    khaki,
    lightblue
  );
  border-color: random-item(
    --theme element-scoped,
    deeppink,
    goldenrod,
    royalblue
  );
}
```

```css
@layer no-support {
  @supports not (color: random-item(auto, red, blue)) {
    body::before {
      content: "Your browser doesn't support the random-item() function";
      background-color: wheat;
      display: block;
      text-align: center;
      padding: 1rem 0;
      margin-bottom: 1rem;
    }
  }
}
```

#### Result

Each card has a random theme, but the border color always matches the background color: pink cards have a deep pink border, yellow cards have a goldenrod border, and blue cards have a royal blue border.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/random-item. Licence: CC BY-SA 2.5, code examples CC0.

# `::scroll-marker` CSS pseudo-element: Examples

See [Creating CSS carousels](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Overflow/Carousels) for other examples that use the `::scroll-marker` pseudo-element.

### Creating carousel scroll markers

In this example, we demonstrate how to create scroll markers on a CSS carousel.

#### HTML

We have a basic HTML `<ul>` list with several `<li>` list items.

```html
<ul>
  <li>Item 1</li>
  <li>Item 2</li>
  <li>Item 3</li>
  <li>Item 4</li>
  <li>Item 5</li>
  <li>Item 6</li>
  <li>Item 7</li>
  <li>Item 8</li>
</ul>
```

#### CSS

We convert our `<ul>` into a scroll snapping overflow container by setting the `display` to `flex`, creating a single, non-wrapping row of `<li>` elements. The `overflow-x` property is set to `auto`, meaning if the items overflow their container on the x-axis, the content will scroll horizontally. We then convert the `<ul>` into a [scroll-snap container](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_snap#scroll_snap_container), ensuring that items always snap into place when the container is scrolled with a `scroll-snap-type` value of `mandatory`.

We create a scroll marker group container with the `scroll-marker-group` property, placing it after all the content.

```css
ul {
  display: flex;
  gap: 4vw;
  padding-left: 0;
  overflow-x: auto;
  overscroll-behavior-x: contain;
  scroll-snap-type: x mandatory;
  scroll-marker-group: after;
}
```

Next, we style the `<li>` elements, using the `flex` property to make them `33%` of the width of the container. The `scroll-snap-align` value of `start` causes the left-hand side of the left-most visible item to snap to the left edge of the container when the content is scrolled.

```css
li {
  list-style-type: none;
  background-color: #eeeeee;
  flex: 0 0 33%;
  height: 100px;
  padding-top: 20px;
  scroll-snap-align: start;
  text-align: center;
}
```

We then use the `::scroll-marker` pseudo-element to create a square marker for each list item with a red border:

```css
li::scroll-marker {
  content: "";
  border: 1px solid red;
  height: 1em;
  width: 1em;
}
```

We also apply styles to the `::scroll-marker-group` pseudo-element to lay out the scroll markers in the center of the row with a `0.4em` gap between each one:

```css
::scroll-marker-group {
  display: flex;
  gap: 0.4em;
  place-content: center;
}
```

Finally, we style the marker of the currently-scrolled element differently from the others, targeting the marker with the `:target-current` pseudo-class.

```css
::scroll-marker:target-current {
  background: red;
}
```

#### Result

### Custom scroll marker numbering and style

This example is the same as the previous one, except that we have applied some different styling to the scroll markers, and used [CSS counters](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Lists) to increment the number shown on each marker. The CSS differences are explained in the next section.

### CSS

In this example, we set a name of a counter we want to increment on each `<li>` — `markers` — using the `counter-increment` property:

```css
li {
  counter-increment: markers;
}
```

We then set the `::scroll-marker` pseudo-element's `content` property to the `counter()` function, passing it the `markers` counter name as an argument. This has the effect of inserting a number into each marker, which increments automatically. The rest of the styling is rudimentary, but it illustrates how the markers can be fully-styled.

```css
li::scroll-marker {
  content: counter(markers);
  font-family: sans-serif;
  width: fit-content;
  height: 1em;
  padding: 5px;
  color: black;
  text-decoration: none;
  border: 2px solid rgb(0 0 0 / 0.15);
  border-radius: 0.5em;
  background-color: #eeeeee;
}
```

For another interesting customization, we include two rules to select the marker of the first and last list items by inserting `:first-child` and `:last-child` into the selector chain, respectively. We give the first marker text content of "First", and the last marker text content of "Last".

```css
li:first-child::scroll-marker {
  content: "First";
}

li:last-child::scroll-marker {
  content: "Last";
}
```

To improve user experience, we set a different color on the markers on `:hover` and use the `:target-current` pseudo-class to set a different `color` and `background-color` on the currently-scrolled element's marker so users know which item is currently in view:

```css
::scroll-marker:hover {
  background-color: #ddcccc;
}

::scroll-marker:target-current {
  background-color: purple;
  color: white;
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::scroll-marker. Licence: CC BY-SA 2.5, code examples CC0.

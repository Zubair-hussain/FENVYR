# CSS container queries: Fallbacks for container queries

For browsers that don't yet support container queries, `grid` and `flex` can be used to create a similar effect for the card component used on this page.
The following example uses a `grid-template-columns` declaration to create a two-column layout for the card component.

```css
.card {
  display: grid;
  grid-template-columns: 2fr 1fr;
}
```

If you want to use a single-column layout for devices with a smaller viewport, you can use a media query to change the grid template:

```css
@media (width <= 700px) {
  .card {
    grid-template-columns: 1fr;
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment/Container_queries. Licence: CC BY-SA 2.5, code examples CC0.

# CSS container queries: Name-only container queries

As well as using a `container-name` along with a [`<container-query>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#container-query), you can query a container using just its name. These so-called **name-only container queries** enable selectively applying styles to elements based on whether they have an ancestor with a specific `container-name` set.

For example, consider the following HTML:

```html
<div id="container">
  <p>I'm in the container.</p>
  <p>I'm also in the container.</p>
</div>
<p>I'm not in the container.</p>
```

If we assign a name to the container:

```css
#container {
  container-name: my-container;
}
```

We can then selectively apply styles only to elements inside that container:

```css
@container my-container {
  p {
    background-color: lime;
    font-size: 1.3rem;
    width: 50vw;
    padding: 0.5rem;
    font-family: sans-serif;
  }
}
```

In this example, the specified styles would be applied only to the first and second `<p>` elements, but not to the third.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment/Container_queries. Licence: CC BY-SA 2.5, code examples CC0.

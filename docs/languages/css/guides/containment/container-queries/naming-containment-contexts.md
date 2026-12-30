# CSS container queries: Naming containment contexts

In the previous section, a container query applied styles based on the nearest ancestor with a containment context.
It's possible to give a containment context a name using the `container-name` property. Once named, the name can be used in a `@container` query so as to target a specific container.
The following example creates a containment context with the name `sidebar`:

```css
.post {
  container-type: inline-size;
  container-name: sidebar;
}
```

You can then target this containment context using the `@container` at-rule:

```css
@container sidebar (width > 700px) {
  .card {
    font-size: 2em;
  }
}
```

More information on naming containment contexts is available on the `container-name` page.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment/Container_queries. Licence: CC BY-SA 2.5, code examples CC0.

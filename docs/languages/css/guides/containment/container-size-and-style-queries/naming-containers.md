# Using container size and style queries: Naming containers

A `<container-condition>` can include an optional case-sensitive `container-name`. A container name makes the container condition more specific — it is evaluated only against elements that have that name set in the `container-name` property.

The `container-name` property specifies a list of query `<container-name>` values that can be used in `@container` rules to target specific query containers; these are case-sensitive `ident` values. Without a `<container-name>`, the query matches only the nearest container ancestor, and without a `<container-query>`, the query will match elements with the specified `container-name` set on them (see [Name-only container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#name-only_container_queries)).

```css
@container [ <container-name>? <container-query>? ]!# {
  /* <stylesheet> */
}
```

Styles inside the named `@container` at rules will be applied only to matching elements inside containers with those names set, which satisfy the container queries.

```css
@container card (orientation: landscape) {
  /* styles */
}

.todo-panel > li {
  container-type: inline-size;
  container-name: card;
}
```

In the above example, the styles within the container query block will apply to the descendants of all `<li>` elements with a width that is greater than their height. Note that other elements with `container-name: card` applied to them that match the size query will also have these styles applied to their elements' descendants.

```css
@container wide (width >= 20em) {
  /* styles applied to descendants of wide .sizeContainer */
}

@container narrow (width < 20em) {
  /* styles applied to descendants of narrow .sizeContainer */
}

.sizeContainer {
  container-type: size;
  container-name: wide narrow;
}
```

In the above example, the element has two container names, `wide` and `narrow`. The descendants of any elements with `class="sizeContainer"` will get the styles from the `wide` or `narrow` query applied.

The default value `container-type: normal` prevents the container from being a size container, but it can still be a [style container](#container_style_queries), and it can still be targeted by a [name-only container query](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#name-only_container_queries). The default value `container-name: none` states the container has no name, but it does not prevent the element from matching unnamed queries.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Containment/Container_size_and_style_queries. Licence: CC BY-SA 2.5, code examples CC0.

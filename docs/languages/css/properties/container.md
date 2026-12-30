# `container` CSS property

The **container** [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property establishes the element as a query container and specifies the name and type of the [containment context](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries#naming_containment_contexts) used in a [container query](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries).

## Constituent properties

This property is a shorthand for the following CSS properties:

- `container-name`
- `container-type`

## Syntax

```css
/* <container-name> */
container: my-layout;

/* <container-name> / <container-type> */
container: my-layout / size;

/* Global Values */
container: inherit;
container: initial;
container: revert;
container: revert-layer;
container: unset;
```

### Values

- `<container-name>`
  - : A case-sensitive name for the containment context.
    More details on the syntax are covered in the `container-name` property page.
- `<container-type>`
  - : The type of containment context.
    More details on the syntax are covered in the `container-type` property page.

## Formal definition

## Formal syntax

## Examples

### Establishing inline size containment

Given the following HTML example which is a card component with an image, a title, and some text:

```html
<div class="post">
  <div class="card">
    <h2>Card title</h2>
    <p>Card content</p>
  </div>
</div>
```

The explicit way to create a container context is to declare a `container-type` with an optional `container-name`:

```css
.post {
  container-type: inline-size;
  container-name: sidebar;
}
```

The `container` shorthand is intended to make this definable in a single declaration:

```css
.post {
  container: sidebar / inline-size;
}
```

You can then target that container by name using the `@container` at-rule:

```css
@container sidebar (width >= 400px) {
  /* <stylesheet> */
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/container. Licence: CC BY-SA 2.5, code examples CC0.

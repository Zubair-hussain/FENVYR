# `will-change` CSS property: Syntax

```css
/* Keyword values */
will-change: auto;
will-change: scroll-position;
will-change: contents;

/* <custom-ident> values */
will-change: transform;
will-change: opacity;

/* multiple values */
will-change: left, top;

/* Global values */
will-change: inherit;
will-change: initial;
will-change: revert;
will-change: revert-layer;
will-change: unset;
```

### Values

The value is either `auto` or one or more comma separated `<animatable-feature>` values:

- `auto`
  - : Indicates that the browser applies whatever heuristics and optimizations it normally does. This is the default value.

- `<animatable-feature>`
  - : Represents one of the following:
    - `scroll-position`
      - : Specifies that the scroll position of the element is expected to change in the near future, indicating the browser can optimize the rendering of overflowing content.

    - `contents`
      - : Specifies that the element's contents, including all the elements in its subtree, are expected to change in the near future, indicating the browser can cache the element less aggressively.

    - `&lt;custom-ident&gt;`
      - : Specifies the name of a CSS property, as an `ident`, whose value is animated or otherwise expected to change in the near future. If the specified `<ident>` represents a property shorthand, all of its longhand components are applied. The value cannot be `will-change`, `none`, `all`, `auto`, `scroll-position`, or `contents`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/will-change. Licence: CC BY-SA 2.5, code examples CC0.

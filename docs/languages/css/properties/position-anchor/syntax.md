# `position-anchor` CSS property: Syntax

```css
/* Single values */
position-anchor: normal;
position-anchor: auto;
position-anchor: none;
position-anchor: --anchor-name;
position-anchor: match-parent;

/* Global values */
position-anchor: inherit;
position-anchor: initial;
position-anchor: revert;
position-anchor: revert-layer;
position-anchor: unset;
```

### Values

- `normal`
  - : If `position-area` is `none`, it behaves as `none`. Otherwise it behaves as `auto`.

- `auto`
  - : Associates a positioned element with its implicit anchor element, if it has one — for example as set by the non-standard HTML [`anchor`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/anchor) attribute.

- `none`
  - : The positioned element is not associated with an anchor element.

- `dashed-ident`
  - : The name of the anchor element to associate the positioned element with, as listed in the anchor element's `anchor-name` property. This is known as the **default anchor specifier**.

- `match-parent`
  - : Uses the same default anchor element as the parent element, or the originating element if this is a [pseudo-element](https://developer.mozilla.org/en-US/docs/Glossary/Pseudo-element), provided that would be an acceptable anchor element (that is [part of the tree](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements#tree-abiding_pseudo-elements)). Otherwise, it has no default anchor element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/position-anchor. Licence: CC BY-SA 2.5, code examples CC0.

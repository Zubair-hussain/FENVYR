# `::view-transition` CSS pseudo-element

The **`::view-transition`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [pseudo-element](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/Pseudo-elements) represents the root of the [view transitions](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API) overlay, which contains all view transition snapshot groups and sits over the top of all other page content.

During a view transition, `::view-transition` is included in the associated pseudo-element tree as explained in [The view transition pseudo-element tree](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using#the_view_transition_pseudo-element_tree). It is the top-level node of this tree, and has one or more `::view-transition-group()`s as children.

`::view-transition` is given the following default styling in the UA stylesheet:

```css
:root::view-transition {
  position: fixed;
  inset: 0;
}
```

All `::view-transition-group()` pseudo-elements are positioned relative to the view transition root.

## Syntax

```css
::view-transition {
  /* ... */
}
```

## Examples

```css
::view-transition {
  background-color: rgb(0 0 0 / 25%);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::view-transition. Licence: CC BY-SA 2.5, code examples CC0.

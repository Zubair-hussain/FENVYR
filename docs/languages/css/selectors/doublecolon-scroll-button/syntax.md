# `::scroll-button()` CSS pseudo-element: Syntax

```css
::scroll-button(<scroll-button-direction>) {
  /* ... */
}
```

### Parameters

- `<scroll-button-direction>`
  - : A value representing which direction of scroll button you want to select. The following values are available:
    - `*`
      - : Selects all the originating element's scroll buttons, allowing styles to be applied to each of them in a single rule.
    - `down`
      - : Selects the button that will scroll the content downward.
    - `left`
      - : Selects the button that will scroll the content left.
    - `right`
      - : Selects the button that will scroll the content right.
    - `up`
      - : Selects the button that will scroll the content upward.
    - `block-end`
      - : Selects the button that will scroll the content in the block-end direction.
    - `block-start`
      - : Selects the button that will scroll the content in the block-start direction.
    - `inline-end`
      - : Selects the button that will scroll the content in the inline-end direction.
    - `inline-start`
      - : Selects the button that will scroll the content in the inline-start direction.

    The specification also defines two other values — `next` and `prev` — but these are not currently supported in any browser.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/::scroll-button. Licence: CC BY-SA 2.5, code examples CC0.

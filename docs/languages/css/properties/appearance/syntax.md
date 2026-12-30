# `appearance` CSS property: Syntax

```css
/* CSS Basic User Interface Module Level 4 values */
appearance: none;
appearance: auto;
appearance: menulist-button;
appearance: textfield;
appearance: base-select;

/* Global values */
appearance: inherit;
appearance: initial;
appearance: revert;
appearance: revert-layer;
appearance: unset;

/* <compat-auto> values have the same effect as 'auto' */
appearance: button;
appearance: checkbox;
```

### Values

The `appearance` property can be applied to all elements and pseudo-elements, but the effect of the specified value, if any, depends on the element to which it is applied.

- `none`
  - : Gives the widget a _primitive_ appearance, making it stylable via CSS, while maintaining the widget's native functionality. This value does not affect non-widgets.

- `auto`
  - : Sets interactive widgets to render with their _OS-native_ appearance. Behaves as `none` on elements with no OS-native styling.

- `base-select`
  - : Relevant only to the `<select>` element and `::picker(select)` pseudo-element, allowing them to be fully styled.

- `<compat-special>`
  - : Has an effect similar to `auto` on certain elements.
    - `textfield`
      - : Causes the appearance of certain `<input>` types to [match the appearance of the `text` type](#try_it).
    - `menulist-button`
      - : When set on the `<select>` element, the drop-down picker's style [matches that of its default state](#setting_the_appearance_of_a_select).

- `<compat-auto>`
  - : Included for backwards compatibility; possible values include `button`, `checkbox`, `listbox`, `menulist`, `meter`, `progress-bar`, `push-button`, `radio`, `searchfield`, `slider-horizontal`, `square-button`, and `textarea`. The values all behave as `auto`: use `auto` instead.

> [!NOTE]
> The specification also defines a `base` value. This is not yet supported by any browser.

#### Non-standard values

Some non-standard values are also supported in some browsers:

- `slider-vertical`
  - : Makes the slider vertical when applied to `<input type="range">` elements. To [create a vertical slider](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Writing_modes/Vertical_controls) you should instead set the `writing-mode` to `vertical-lr` and the `direction` to `rtl`.

- `-apple-pay-button`
  - : Displays the Apple Pay logo when set on a `<button>`, `<a>`, or `<input>` element of type `button` or `reset`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/appearance. Licence: CC BY-SA 2.5, code examples CC0.

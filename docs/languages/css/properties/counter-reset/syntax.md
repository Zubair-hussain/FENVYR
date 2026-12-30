# `counter-reset` CSS property: Syntax

```css
/* Keyword value */
counter-reset: none;

/* Regular counters with default initial values */
counter-reset: my-counter;
counter-reset: another-counter;

/* Regular counters with an initial value */
counter-reset: my-counter -3;
counter-reset: another-counter 15;

/* Reversed counters */
counter-reset: reversed(my-counter);
counter-reset: reversed(my-counter) 3;
counter-reset: reversed(another-counter) 15;

/* Multiple counters */
counter-reset: my-counter -3 another-counter 15;
counter-reset: reversed(pages) items 1 reversed(sections) 4;

/* Global values */
counter-reset: inherit;
counter-reset: initial;
counter-reset: revert;
counter-reset: revert-layer;
counter-reset: unset;
```

### Values

This property is specified as a space-separated list of counter or reversed counter names, each optionally followed by an `<integer>`, or the keyword `none`:

- `&lt;custom-ident&gt;`
  - : Specifies the counter name to create and initialize. The `reversed()` functional notation can be used to create a reversed counter.
- `&lt;integer&gt;`
  - : Specifies the initial value to set on the newly created counter.
    If not specified, defaults to `0` for regular counters. The initial value for reversed counters is calculated automatically.
- `none`
  - : Specifies that no counters are created.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/counter-reset. Licence: CC BY-SA 2.5, code examples CC0.

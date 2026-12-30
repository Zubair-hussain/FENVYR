# timeline-trigger-name CSS property: Syntax

```css
/* Keyword */
timeline-trigger-name: none;

/* Single dashed ident */
timeline-trigger-name: --my-trigger;
timeline-trigger-name: --my-other-trigger;

/* Multiple dashed idents */
timeline-trigger-name: --my-trigger, --my-other-name;

/* Global values */
timeline-trigger-name: inherit;
timeline-trigger-name: initial;
timeline-trigger-name: revert;
timeline-trigger-name: revert-layer;
timeline-trigger-name: unset;
```

### Values

Specified as one or more `dashed-ident` values separated by commas, or the keyword `none`.

- `none`
  - : Specifies that the element does not define any scroll-triggered animation triggers.
- `dashed-ident`
  - : Specifies the name of the timeline trigger.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/timeline-trigger-name. Licence: CC BY-SA 2.5, code examples CC0.

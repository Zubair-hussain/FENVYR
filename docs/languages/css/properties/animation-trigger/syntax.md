# animation-trigger CSS property: Syntax

```css
/* Keywords */
animation-trigger: none;

/* One trigger */
animation-trigger: --my-trigger play;
animation-trigger: --my-other-trigger play-once;
animation-trigger: --my-trigger play-forwards play-backwards;
animation-trigger: --my-other-trigger play reset;

/* Multiple values */
animation-trigger:
  none,
  -forwards play-backwards,
  --my-other-trigger play reset;

/* Global values */
animation-trigger: inherit;
animation-trigger: initial;
animation-trigger: revert;
animation-trigger: revert-layer;
animation-trigger: unset;
```

### Values

Specified as a comma-separated list of values. Each value is either the keyword `none` or a `dashed-ident` followed by one or two `animation-action` values.

- `none`
  - : The associated animation is not a triggered animation.
- `dashed-ident`
  - : A custom identifier defining the name of the trigger that will trigger the animation.
- `animation-action`
  - : An `<animation-action>`: The keywords `none`, `play`, `play-forwards`, `play-backwards`, `play-once`, `pause`, `replay`, or `reset`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation-trigger. Licence: CC BY-SA 2.5, code examples CC0.

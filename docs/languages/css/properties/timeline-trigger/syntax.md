# timeline-trigger CSS property: Syntax

```css
/* Keyword */
timeline-trigger: none;

/* Name | source */
timeline-trigger: --t view();
timeline-trigger: --t --my-timeline;

/* Name | source | activation range */
timeline-trigger: --t view() contain;
timeline-trigger: --t --my-timeline entry exit 50%;

/* Name | source | activation range | active range */
timeline-trigger: --t view() contain / cover;
timeline-trigger: --t --my-timeline entry / entry exit 50%;

/* Multiple triggers */
timeline-trigger:
  --t view(),
  --other-trigger --my-timeline entry / entry 50% exit 50%;

/* Global values */
timeline-trigger: inherit;
timeline-trigger: initial;
timeline-trigger: revert;
timeline-trigger: revert-layer;
timeline-trigger: unset;
```

### Values

This property is specified as the keyword `none` or a comma-separated list of `<timeline-trigger>` values:

- `none`
  - : Specifies that the element does not create a trigger, resetting all four longhand properties to their default values.
- `<timeline-trigger>`
  - : Specified as a space-separated list of the following values:
    - `<'timeline-trigger-name'>`
      - : Specifies the `timeline-trigger-name` value representing the trigger's identifying name. Defaults to `none`.
    - `<'timeline-trigger-source'>`
      - : Specifies the `timeline-trigger-source` value representing the trigger's timeline. Defaults to `auto`.
    - `<'timeline-trigger-activation-range'>` (optional)
      - : Specifies the `timeline-trigger-activation-range` value representing the trigger's activation range. Defaults to `normal`, which is equivalent to `cover 0% cover 100%` for a [view progress timeline](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#view_progress_timelines) `timeline-trigger-source`, and `0% 100%` for a [scroll progress timeline](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Scroll-driven_animations/Timelines#scroll_progress_timelines) `timeline-trigger-source`.
    - `<'timeline-trigger-active-range'>` (optional)
      - : Preceded by a slash (`/`), specifies the `timeline-trigger-active-range` value representing the trigger's activation range. Defaults to `auto`, which sets the `<'timeline-trigger-active-range'>` to the same value as the `<'timeline-trigger-activation-range'>`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/timeline-trigger. Licence: CC BY-SA 2.5, code examples CC0.

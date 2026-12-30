# Popover API: CSS features

- `::backdrop`
  - : The `::backdrop` pseudo-element is a full-screen element placed directly behind popover elements, allowing effects to be added to the page content behind the popover(s) if desired (for example blurring it out).
- `interest-delay`, `interest-delay-start`, and `interest-delay-end` (experimental)
  - : The `interest-delay` shorthand property and its related `interest-delay-start` and `interest-delay-end` longhands can be used to add a delay between the user showing or losing interest and the browser acting on that change.
- `:interest-source` and `:interest-target`
  - : These selectors can be used to apply styles to the interest invoker and its associated target element, respectively, only when interest is indicated.
- `:popover-open`
  - : The `:popover-open` pseudo-class matches a popover element only when it is in the showing state — it can be used to style popover elements when they are showing.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Popover_API. Licence: CC BY-SA 2.5, code examples CC0.

# Stacking context: Features creating stacking contexts

A stacking context is formed, anywhere in the document, by any element in the following scenarios:

- Root element of the document (`<html>`).
- Element with a `position` value `absolute` or `relative` and `z-index` value other than `auto`.
- Element with a `position` value `fixed` or `sticky`.
- Element with a `container-type` value `size` or `inline-size` set (See [container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries)).
- Element that is a [flex item](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout/Basic_concepts) with a `z-index` value other than `auto`.
- Element that is a [grid item](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Basic_concepts#layering_items_with_z-index) with `z-index` value other than `auto`.
- Element with an `opacity` value less than `1`.
- Element with a `mix-blend-mode` value other than `normal`.
- Element with any of the following properties with a value other than `none`:
  - `transform`
  - `scale`
  - `rotate`
  - `translate`
  - `filter`
  - `backdrop-filter`
  - `perspective`
  - `clip-path`
  - `mask` / `mask-image` / `mask-border`

- Element with the `isolation` value `isolate`.
- Element with a `will-change` value specifying any property that would create a stacking context on non-initial value.
- Element with a `contain` value of `layout` or `paint`, or a composite value that includes either of these values (i.e., `contain: strict`, `contain: content`).
- Element placed into the [top layer](https://developer.mozilla.org/en-US/docs/Glossary/Top_layer) and its corresponding `::backdrop`. Examples include [fullscreen](https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API) and [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) elements.
- Element that has had stacking context-creating properties (such as `opacity`) animated using `@keyframes`, with `animation-fill-mode` set to [`forwards`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/animation-fill-mode#forwards).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Positioned_layout/Stacking_context. Licence: CC BY-SA 2.5, code examples CC0.

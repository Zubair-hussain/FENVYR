# `overlay` CSS property

> This is experimental.

The **`overlay`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property specifies whether an element appearing in the [top layer](https://developer.mozilla.org/en-US/docs/Glossary/Top_layer) (for example, a shown [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) or modal `<dialog>` element) is actually rendered in the top layer. This property is only relevant within a list of `transition-property` values, and only if `allow-discrete` is set as the `transition-behavior`.

It is important to note that `overlay` can _only_ be set by the browser — author styles cannot change the `overlay` value of any element. You can, however, add `overlay` to the [list of transition properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-property) set on an element. This causes its removal from the top layer to be deferred so it can be animated instead of disappearing immediately.

> [!NOTE]
> When transitioning `overlay`, you need to set [`transition-behavior: allow-discrete`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transition-behavior) on the transition so that it will animate. `overlay` animations differ from normal [discrete animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Animatable_properties#discrete) in that the visible (i.e., `auto`) state will always be shown for the full duration of the transition, regardless of whether it is the start or end state.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/overlay. Licence: CC BY-SA 2.5, code examples CC0.

# Popover API: Extensions to other interfaces

### Instance methods

- `HTMLElement.hidePopover()`
  - : Hides a popover element by removing it from the top layer and styling it with `display: none`.
- `HTMLElement.showPopover()`
  - : Shows a popover element by adding it to the top layer.
- `HTMLElement.togglePopover()`
  - : Toggles a popover element between the showing and hidden states.

### Instance properties

- `interestForElement` (experimental)
  - : Gets or sets a reference to the element being targeted by an interest invoker. If an HTML or SVG interest invoker references a target element in its `interestfor` attribute, that element will be referenced in the equivalent DOM object's `interestForElement` property. Available on the `HTMLButtonElement`, `HTMLAnchorElement`, `HTMLAreaElement`, and `SVGAElement` interfaces.
- `HTMLElement.popover`
  - : Gets and sets an element's popover state via JavaScript (`"auto"`, `"hint"`, or `"manual"`), and can be used for feature detection. Reflects the value of the [`popover`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/popover) global HTML attribute.
- `HTMLButtonElement.popoverTargetElement` and `HTMLInputElement.popoverTargetElement`
  - : Gets and sets the popover element being controlled by the control button. The JavaScript equivalent of the [`popovertarget`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#popovertarget) HTML attribute.
- `HTMLButtonElement.popoverTargetAction` and `HTMLInputElement.popoverTargetAction`
  - : Gets and sets the action to be performed (`"hide"`, `"show"`, or `"toggle"`) on the popover element being controlled by the control button. Reflects the value of the [`popovertargetaction`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#popovertargetaction) HTML attribute.

### Events

- `beforetoggle` event
  - : Fired just before a popover element's state changes between showing and hidden, or vice versa.
    Can be used to prevent a popover from opening, or to update other elements that need to be triggered by popover state.
- `toggle` event
  - : Fired just after a popover element's state changes between showing and hidden, or vice versa.
- `interest` (experimental)
  - : Fired on an interest invoker's target element when interest is shown, allowing code to be run in response.
- `loseinterest` (experimental)
  - : Fired on an interest invoker's target element when interest is lost, allowing code to be run in response.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Popover_API. Licence: CC BY-SA 2.5, code examples CC0.

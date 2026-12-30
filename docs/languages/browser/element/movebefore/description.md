# Element: moveBefore() method: Description

The `moveBefore()` method moves a given node to a new place in the DOM. It provides similar functionality to the `Node.insertBefore()` method, except that it doesn't remove and then reinsert the node. This means that the state of the node (which would be reset if moving it with `insertBefore()` and similar mechanisms) is preserved after the move. This includes:

- [Animation](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations) and [transition](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions) state.
- `<iframe>` loading state.
- Interactivity states (for example, `:focus` and `:active`).
- [Fullscreen](https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API) element state.
- Open/close state of [popovers](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API).
- Modal state of `<dialog>` elements (modal dialogs will not be closed).

The play state of `<video>` and `<audio>` elements is not included in the above list, as these elements retain their state when removed and reinserted, regardless of the mechanism used.

When observing changes to the DOM using a `MutationObserver`, nodes moved with `moveBefore()` will be recorded with a [removed node](https://developer.mozilla.org/en-US/docs/Web/API/MutationRecord/removedNodes) and an [added node](https://developer.mozilla.org/en-US/docs/Web/API/MutationRecord/addedNodes).

### `moveBefore()` constraints

There are some constraints to be aware of when using `moveBefore()`:

- It can only work when moving a node within the same document.
- It won't work if you try to move a node that is not connected to the DOM to an already connected parent, or vice versa.

In such cases, `moveBefore()` will fail with a `HierarchyRequestError` exception. If the above constraints are requirements for your particular use case, you should use `Node.insertBefore()` instead, or use [`try...catch`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/try...catch) to handle the errors that arise from such cases.

### Moving custom elements while preserving state

Each time a [custom element's](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements) position in the DOM is updated via `Element.moveBefore()`, or similar methods such as `Node.insertBefore()`, its `disconnectedCallback()` and `connectedCallback()` lifecycle callbacks are fired. Since these callbacks are typically used to implement any required initialization or cleanup code to run at the start or end of the element's lifecycle, running them when the element is moved (rather than removed or inserted) may cause problems with its state.

You can use the `connectedMoveCallback()` callback to preserve a custom element's state. When using `moveBefore()` to move a custom element, `connectedMoveCallback()` is run instead of `connectedCallback()` and `disconnectedCallback()`.

See [Moving custom elements](https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_custom_elements#lifecycle_callbacks_and_state-preserving_moves) for further information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/moveBefore. Licence: CC BY-SA 2.5, code examples CC0.

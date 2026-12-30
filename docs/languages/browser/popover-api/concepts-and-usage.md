# Popover API: Concepts and usage

A very common pattern on the web is to show content over the top of other content, drawing the user's attention to specific important information or actions that need to be taken. This content can take several different names — overlays, popups, popovers, dialogs, etc. We will refer to them as popovers through the documentation. Generally speaking, these can be:

- **modal**, meaning that while a popover is being shown, the rest of the page is rendered non-interactive until the popover is actioned in some way (for example an important choice is made).
- **non-modal**, meaning that the rest of the page can be interacted with while the popover is being shown.

Popovers created using the Popover API are always non-modal. If you want to create a modal popover, a `<dialog>` element is the right way to go. There is significant overlap between the two — you might for example want to create a popover that persists, but control it using HTML. You can turn a `<dialog>` element into a popover (`<dialog popover>` is perfectly valid) if you want to combine popover control with dialog semantics.

Typical use cases for the popover API include user-interactive elements like action menus, custom "toast" notifications, form element suggestions, content pickers, or teaching UI.

You can create popovers in multiple ways:

- Via a set of new HTML attributes. A simple popover with a toggle button can be created using the following code:

  ```html
  <button popovertarget="mypopover">Toggle the popover</button>
  <div id="mypopover" popover>Popover content</div>
  ```

- Via a JavaScript API. For example, `HTMLElement.togglePopover()` can be used to toggle a popover between shown and hidden.

The Popover API also provides events to react to a popover being toggled and CSS features to aid in styling popovers. See [Using the popover API](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using) for a detailed guide to the API.

From an accessibility perspective, connecting a button to a popover with `popovertarget` automatically handles keyboard focus order, exposes expanded/collapsed state, and (when needed) links the invoker to the open popover. However, `popover` itself does not confer a widget role — authors are still responsible for choosing an appropriate semantic HTML element or ARIA role for the popover's content. See [Popover accessibility features](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using#popover_accessibility_features) for details.

A related feature — **interest invokers** — can be used to show popovers on hover/focus, without requiring JavaScript. Check out [Using interest invokers](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers) to learn more.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Popover_API. Licence: CC BY-SA 2.5, code examples CC0.

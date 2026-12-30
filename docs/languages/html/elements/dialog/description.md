# `<dialog>` HTML dialog element: Description

The HTML `<dialog>` element is used to create both modal and non-modal dialog boxes.
Modal dialog boxes block interaction with other UI elements, making the rest of the page [inert](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/inert#:~:text=When,clicked), while non-modal dialog boxes allow interaction with the rest of the page.

### Controlling dialogs using JavaScript

JavaScript can be used to display and close the `<dialog>` element.
You can use the `showModal()` method to display a modal dialog and the `show()` method to display a non-modal dialog. The dialog box can be closed using the `close()` method or using the [`dialog`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/form#method) method when submitting a `<form>` that is nested within the `<dialog>` element.
Modal dialogs can also be closed by pressing the <kbd>Esc</kbd> key.

### Modal dialogs using invoker commands

Modal dialogs can be declaratively opened and closed using the [Invoker Commands API](https://developer.mozilla.org/en-US/docs/Web/API/Invoker_Commands_API) HTML attributes [`commandfor`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#commandfor) and [`command`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#command), which can be set on `<button>` elements.

The `command` attribute sets the particular command that is to be sent when the `<button>` element is clicked, while `commandfor` sets the `id` of the target dialog.
The commands that can be sent for dialogs are [`"show-modal"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#show-modal), [`"close"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#close), and [`"request-close"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#request-close).

The HTML below demonstrates how to apply the attributes to a `<button>` element so it can be pressed to open a modal `<dialog>` with an `id` of "my-dialog".

```html
<button command="show-modal" commandfor="my-dialog">Open dialog</button>

<dialog id="my-dialog">
  <p>This dialog was opened using an invoker command.</p>
  <button commandfor="my-dialog" command="close">Close</button>
</dialog>
```

### Non-modal dialogs using popover commands

Non-modal dialogs can be declaratively opened, closed, and toggled using the [Popover API](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) HTML attributes [`popovertarget`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#popovertarget) and [`popovertargetaction`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#popovertargetaction), which can be defined on `<button>` and `<input>` elements.

The `<dialog>` must be turned into a popover by adding the `popover` attribute.
You can then use `popovertarget` on a button/input to indicate the target popover, and `popovertargetaction` to specify the action to occur on the popover when the button is clicked.
Note that, because the dialog is a popover, it will be non-modal, so you can close it by clicking outside the dialog.

The HTML below shows how to apply the attributes to a `<button>` element so it can be pressed to show and hide a non-modal `<dialog>` with an `id` of "my-dialog".

```html
<button popovertarget="my-dialog">Open dialog</button>

<dialog id="my-dialog" popover>
  <p>This dialog was opened using a popovertargetaction attribute.</p>
  <button popovertarget="my-dialog" popovertargetaction="hide">Close</button>
</dialog>
```

The Popover API also provides properties that can be used to get and set the state in JavaScript.

### Closing dialogs

It is important to provide a closing mechanism for every `<dialog>` element, and to ensure that this works on devices that might not have a physical keyboard.

There are numerous ways to close a dialog:

- Submitting the form within the `<dialog>` element with `method="dialog"` set on the `<form>` element (see the [Using the dialog open attribute](#using_the_dialog_open_attribute) example).
- Clicking outside the dialog area when "light dismiss" is enabled (see the [Popover API HTML attributes](#popover_api_html_attributes) example).
- Pressing the <kbd>Esc</kbd> key, in dialogs where it is enabled (see the [Popover API HTML attributes](#popover_api_html_attributes) example).
- Calling the `HTMLDialogElement.close()` method (see the [modal example](#creating_a_modal_dialog)).

### CSS Styling

A `<dialog>` can be selected using its element name (like any other element), and you can also match its state using pseudo-classes such as [`:modal`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/:modal) and [`:open`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/:open).

The CSS `::backdrop` pseudo-element can be used to style the backdrop of a modal dialog, which is displayed behind the `<dialog>` element when the dialog is displayed using the `HTMLDialogElement.showModal()` method.
This pseudo-element could be used, for example, to blur, darken, or otherwise obfuscate the inert content behind the modal dialog.

### Additional notes

- HTML `<form>` elements can be used to close a dialog box if they have the attribute `method="dialog"` or if the button used to submit the form has [`formmethod="dialog"`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#formmethod) set. When a `<form>` within a `<dialog>` is submitted via the `dialog` method, the dialog box closes, the states of the form controls are saved but not submitted, and the `returnValue` property gets set to the value of the button that was activated.
- The [`autofocus`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/autofocus) attribute should be added to the element the user is expected to interact with immediately upon opening a modal dialog. If no other element involves more immediate interaction, it is recommended to add `autofocus` to the close button inside the dialog, or the dialog itself if the user is expected to click/activate it to dismiss.
- Do not add the `tabindex` property to the `<dialog>` element as it is not interactive and does not receive focus. The dialog's contents, including the close button contained in the dialog, can receive focus and be interactive.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/dialog. Licence: CC BY-SA 2.5, code examples CC0.

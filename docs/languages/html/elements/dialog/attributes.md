# `<dialog>` HTML dialog element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

> [!WARNING]
> The `tabindex` attribute must not be used on the `<dialog>` element. See [Additional notes](#additional_notes).

- `closedby`
  - : Specifies the types of user actions that can be used to close the `<dialog>` element. This attribute distinguishes three methods by which a dialog might be closed:
    - A _light dismiss user action_, in which the `<dialog>` is closed when the user clicks or taps outside it. This is equivalent to the ["light dismiss" behavior of "auto" state popovers](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using#auto_state_and_light_dismiss).
    - A _platform-specific user action_, such as pressing the <kbd>Esc</kbd> key on desktop platforms, or a "back" or "dismiss" gesture on mobile platforms.
    - A developer-specified mechanism such as a `<button>` with a [`click`](https://developer.mozilla.org/en-US/docs/Web/API/Element/click_event) handler that invokes `HTMLDialogElement.close()` or a `<form>` submission.

    Possible values are:
    - `any`
      - : The dialog can be dismissed using any of the three methods.
    - `closerequest`
      - : The dialog can be dismissed with a platform-specific user action or a developer-specified mechanism.
    - `none`
      - : The dialog can only be dismissed with a developer-specified mechanism.

    If the `<dialog>` element does not have a valid `closedby` value specified, then
    - if it was opened using `showModal()`, it behaves as if the value was `"closerequest"`
    - otherwise, it behaves as if the value was `"none"`.

- `open`
  - : Indicates that the dialog box is active and is available for interaction. If the `open` attribute is not set, the dialog box will not be visible to the user.
    It is recommended to use the `.show()` or `.showModal()` method to render dialogs, rather than the `open` attribute. If a `<dialog>` is opened using the `open` attribute, it is non-modal.

    > [!NOTE]
    > While you can toggle between the open and closed states of non-modal dialog boxes by toggling the presence of the `open` attribute, this approach is not recommended. See `open` for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/dialog. Licence: CC BY-SA 2.5, code examples CC0.

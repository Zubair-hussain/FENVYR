# `<button>` HTML button element: Examples

### Creating a basic button

This example creates a clickable button.
The `type="button"` attribute ensures the button has no default behavior.
You can make this button interactive using JavaScript or attributes such as `command` and `commandfor`.

```html
<button type="button" name="button">I'm a button</button>
```

### Using the `request-close` value for the `command` attribute

The dialog in this example has two radio buttons that control whether or not the dialog can be closed.
Select **Yes** or **No**, and then click **Request to Close** to try to close the dialog.
If **Yes** is selected, the dialog closes; if **No** is selected, the dialog stays open and shows a message instead.

```html
<button type="button" commandfor="mydialog" command="show-modal">
  Open Dialog
</button>
<dialog id="mydialog">
  <div class="wrapper">
    <form>
      <fieldset>
        <legend>Allow this dialog to close when requested?</legend>
        <div>
          <input type="radio" id="no" name="close" value="no" checked />
          <label for="no">No</label>
        </div>
        <div>
          <input type="radio" id="yes" name="close" value="yes" />
          <label for="yes">Yes</label>
        </div>
      </fieldset>
    </form>
    <button commandfor="mydialog" command="request-close">
      Request to Close
    </button>
    <p class="warning" hidden>You must choose "Yes" to close this dialog.</p>
  </div>
</dialog>
```

```css
.warning {
  color: tomato;
}
```

```js
const dialog = document.querySelector("dialog");
const radio = document.querySelector("form").elements["close"];
const warning = document.querySelector(".warning");

dialog.addEventListener("cancel", (e) => {
  if (!e.cancelable) return;
  if (radio.value === "no") {
    warning.hidden = false;
    e.preventDefault();
  } else {
    warning.hidden = true;
  }
});
```

The **Open Dialog** button opens the `<dialog>` element using `command="show-modal"`.

The **Request to Close** button has `command="request-close"`, which targets the `<dialog>` element using the `commandfor="mydialog"` attribute. When it's clicked, it asks the `<dialog>` if it can be closed (unlike the `command="close"` attribute, which would close the `<dialog>` immediately).
This checks if the `<dialog>` is [`cancelable`](https://developer.mozilla.org/en-US/docs/Web/API/Event/cancelable) using a `cancel` event.

When the event is `cancelable`, the value of the radio buttons is checked:

- If set to `yes`, the dialog is closed.
- If set to `no`, the `hidden` attribute is turned off on the warning and the [`preventDefault()`](https://developer.mozilla.org/en-US/docs/Web/API/Event/preventDefault) method is called, which prevents the default `<dialog>` closing behavior.

### Using the `value` attribute with dialog `close` command

This example demonstrates how to use the button `value` attribute with `close` command to populate the value of a dialog's `returnValue` property.

When either the **Cancel** or **Delete** button is clicked, the dialog closes and sets its `returnValue` to the button's `value` attribute.
The `close` event listener checks `dialog.returnValue` to determine which action the user chose and logs the result to the screen.

#### HTML

The HTML first defines a **Delete Record** button that uses the `commandfor` attribute to specify the dialog to be opened.

Within the dialog **Cancel** and **Delete** buttons use the `commandfor` attribute to indicate that they apply to the current dialog.
They also set the `command` attribute to "close" and set the `value` attribute to "cancel" and "delete" respectively — the value of the selected button is automatically copied to the dialog `returnValue` when the button is clicked.

```html
<button commandfor="confirm-dialog" command="show-modal">Delete Record</button>
<dialog id="confirm-dialog">
  <header>
    <h1>Delete Record?</h1>
  </header>
  <p>Are you sure? This action cannot be undone</p>
  <footer>
    <button commandfor="confirm-dialog" command="close" value="cancel">
      Cancel
    </button>
    <button commandfor="confirm-dialog" command="close" value="delete">
      Delete
    </button>
  </footer>
</dialog>
```

```html
<pre id="log"></pre>
```

```css
#log {
  height: 20px;
}
```

```js
const logElement = document.querySelector("#log");
function log(text) {
  logElement.innerText = text;
}
```

#### JavaScript

The code uses a `close` event listener to log the dialog's `returnValue`.

```js
const dialog = document.getElementById("confirm-dialog");

dialog.addEventListener("close", () => {
  switch (dialog.returnValue) {
    case "cancel":
      log("Cancel was clicked");
      break;
    case "delete":
      log("Delete was clicked");
      break;
    default:
      log("Closed with value:", dialog.returnValue);
  }
});
```

#### Results

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/button. Licence: CC BY-SA 2.5, code examples CC0.

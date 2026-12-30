# BeforeInstallPromptEvent

> This is experimental.
> This is not standard.

The **`BeforeInstallPromptEvent`** is the interface of the `beforeinstallprompt` event fired at the `Window` object before a user is prompted to "install" a website to a home screen on mobile.

This interface inherits from the `Event` interface.

## Constructor

- `BeforeInstallPromptEvent()`(not standard) (experimental)
  - : Creates a new `BeforeInstallPromptEvent` object.

## Instance properties

_Inherits properties from its parent, `Event`._

- `BeforeInstallPromptEvent.platforms` (read-only)(not standard) (experimental)
  - : Returns an array of string items containing the platforms on which the event was dispatched. This is provided for user agents that want to present a choice of versions to the user such as, for example, "web" or "play" which would allow the user to choose between a web version or an Android version.
- `BeforeInstallPromptEvent.userChoice` (read-only)(not standard) (experimental)
  - : Returns a `Promise` that resolves to an object describing the user's choice when they were prompted to install the app.

## Instance methods

- `BeforeInstallPromptEvent.prompt()`(not standard) (experimental)
  - : Show a prompt asking the user if they want to install the app. This method returns a `Promise` that resolves to an object describing the user's choice when they were prompted to install the app.

## Examples

In the following example an app provides its own install button, which has an `id` of `"install"`. Initially the button is hidden.

```html
<button id="install" hidden>Install</button>
```

The `beforeinstallprompt` handler:

- Cancels the event, which prevents the browser displaying its own install UI on some platforms
- Assigns the `BeforeInstallPromptEvent` object to a variable, so it can be used later
- Reveals the app's install button.

```js
let installPrompt = null;
const installButton = document.querySelector("#install");

window.addEventListener("beforeinstallprompt", (event) => {
  event.preventDefault();
  installPrompt = event;
  installButton.removeAttribute("hidden");
});
```

When clicked, the app's install button:

- Calls the `prompt()` method of the stored event object, to trigger the installation prompt.
- Resets its state by clearing the `installPrompt` variable and hiding itself again.

```js
installButton.addEventListener("click", async () => {
  if (!installPrompt) {
    return;
  }
  const result = await installPrompt.prompt();
  console.log(`Install prompt was: ${result.outcome}`);
  installPrompt = null;
  installButton.setAttribute("hidden", "");
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/BeforeInstallPromptEvent. Licence: CC BY-SA 2.5, code examples CC0.

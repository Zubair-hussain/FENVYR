# InstallResultEvent

> This is experimental.

The **`InstallResultEvent`** interface represents events that fire when a browser's attempt to install a [progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps) — initiated by the user pressing an `<install>` button — has finished.

## Constructor

- `InstallResultEvent()` (experimental)
  - : Creates a new `InstallResultEvent` object instance.

## Instance properties

_This interface also inherits the properties of its parent, `Event`._

- `InstallResultEvent.result` (read-only) (experimental)
  - : An enumerated value representing the result of the PWA installation.

## Examples

### Querying installation

Given an `<install>` element, we can check its installation result by adding an `installresult` event listener. Inside the event handler, we use a [`switch`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/switch) statement to query the `result` property and log a human-readable description.

```js
const installElem = document.querySelector("install");

installElem.addEventListener("installresult", (e) => {
  switch (e.result) {
    case "success":
      console.log("Installation was successful.");
      break;
    case "aborted":
      console.log("Installation was aborted by the user or the user agent.");
      break;
    case "invalid-data":
      console.log(
        "Installation failed because of a data issue, such as a badly-formed manifest or a missing manifest URL or manifestId.",
      );
      break;
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/InstallResultEvent. Licence: CC BY-SA 2.5, code examples CC0.

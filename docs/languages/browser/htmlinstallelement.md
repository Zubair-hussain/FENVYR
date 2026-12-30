# HTMLInstallElement

> This is experimental.

The **`HTMLInstallElement`** interface of the [HTML DOM API](https://developer.mozilla.org/en-US/docs/Web/API/HTML_DOM_API) represents the `<install>` element, and provides access to its properties and events. The `<install>` element creates a button that, when pressed, instructs the browser to install a [progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps).

## Instance properties

_Also inherits properties from its parent interface, `HTMLElement`._

- `invalidReason` (read-only) (experimental)
  - : An enumerated value representing the reason why the `<install>` element is invalid.
- `isValid` (read-only) (experimental)
  - : A boolean value indicating whether the `<install>` element is valid or invalid.
- `manifest` (experimental)
  - : A string representing the URL of the [web app manifest](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest) defining the app to be installed. Reflects the value of the associated `<install>` element's [`manifest`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/install#manifest) attribute.
- `manifestId` (experimental)
  - : A string representing the ID of the PWA to be installed. Reflects the value of the associated `<install>` element's [`manifestId`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/install#manifestid) attribute.

## Instance methods

_Inherits properties from its parent interface, `HTMLElement`._

## Events

_Also inherits events from its parent interface, `HTMLElement`._

- `installresult` (experimental)
  - : Fired when a PWA installation attempt initiated using an `<install>` element completes; it can be used to report whether the installation attempt was successful.
- `validationstatuschange` (experimental)
  - : Fired whenever the `<install>` element's validation status changes. This change is reflected in a change to the `invalidReason` property and, if the element has become valid or invalid, also in a change to the `isValid` property.

## Description

The `HTMLInstallElement` interface represents the `<install>` element, which creates a button to install a [progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps) on the user's device. The button is more consistent, flexible, and easier to discover than the browser's built-in install functionality.

You can check whether an installation was successful by listening for the `installresult` event and querying the event object's `result` property.

When an `<install>` element is invalid (see [invalidation and blocking](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Permission_elements#validation_and_blocking)), it is prevented from functioning. You can check whether it is invalid by querying the `HTMLInstallElement.isValid` property. You can also return the reason why it is invalid via the `HTMLInstallElement.invalidReason` property.

## Examples

See also our [PWA install demos](https://mdn.github.io/pwa-examples/install-demos/).

### Basic usage

If a PWA landing page has an `<install>` element included on it:

```html
<install></install>
```

We can grab a reference to it and access its properties:

```js
const installElem = document.querySelector("install");
console.log(installElem.manifestId);
console.log(installElem.manifest);
console.log(installElem.isValid);
console.log(installElem.invalidReason);
```

If we want to track whether the installation was successful when the install button is pressed, we can add an `installresult` event listener, and query the event object's `result` property:

```js
installElem.addEventListener("installresult", (e) => {
  console.log(`Install result: ${e.result}`);
});
```

We can also query changes in the `<install>` element's validation status using a `validationstatuschange` event listener:

```js
installElem.addEventListener("validationstatuschange", (e) => {
  console.log(e);
  console.log(installElem.isValid);
  if (!installElem.isValid) {
    console.log(installElem.invalidReason);
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInstallElement. Licence: CC BY-SA 2.5, code examples CC0.

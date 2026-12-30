# PaymentManager

> This is experimental.

The **`PaymentManager`** interface of the `Web-based Payment Handler API` is used to manage various aspects of payment app functionality.

It is accessed via the `ServiceWorkerRegistration.paymentManager` property.

## Instance properties

- `userHint` (experimental)
  - : Provides a hint for the browser to display along with the payment app's name and icon in the Web-based Payment Handler UI.

## Instance methods

- `enableDelegations()` (experimental)
  - : Delegates responsibility for providing various parts of the required payment information to the payment app rather than collecting it from the browser (for example, via autofill).

## Examples

```js
navigator.serviceWorker.register("serviceworker.js").then((registration) => {
  registration.paymentManager.userHint = "Card number should be 16 digits";

  registration.paymentManager
    .enableDelegations(["shippingAddress", "payerName"])
    .then(() => {
      // …
    });

  // …
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PaymentManager. Licence: CC BY-SA 2.5, code examples CC0.

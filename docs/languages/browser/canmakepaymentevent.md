# CanMakePaymentEvent

> This is experimental.

The **`CanMakePaymentEvent`** interface of the `Web-based Payment Handler API` is the event object for the `canmakepayment` event, fired on a payment app's service worker to check whether it is ready to handle a payment. Specifically, it is fired when the merchant website calls the `PaymentRequest()` constructor.

## Constructor

- `CanMakePaymentEvent()` (experimental)
  - : Creates a new `CanMakePaymentEvent` object instance.

## Instance methods

- `respondWith()` (experimental)
  - : Enables the service worker to respond appropriately to signal whether it is ready to handle payments.

## Examples

```js
self.addEventListener("canmakepayment", (e) => {
  e.respondWith(
    new Promise((resolve, reject) => {
      someAppSpecificLogic()
        .then((result) => {
          resolve(result);
        })
        .catch((error) => {
          reject(error);
        });
    }),
  );
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CanMakePaymentEvent. Licence: CC BY-SA 2.5, code examples CC0.

# Web-based Payment Handler API: Extensions to other interfaces

- `canmakepayment` event
  - : Fired on a payment app's `ServiceWorkerGlobalScope` when it has been successfully registered, to signal that it is ready to handle payments.
- `paymentrequest` event
  - : Fired on a payment app's `ServiceWorkerGlobalScope` when a payment flow has been initiated on the merchant website via the `PaymentRequest.show()` method.
- `ServiceWorkerRegistration.paymentManager`
  - : Returns a payment app's `PaymentManager` instance, which is used to manage various payment app functionality.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web-Based_Payment_Handler_API. Licence: CC BY-SA 2.5, code examples CC0.

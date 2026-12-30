# Web-based Payment Handler API: Interfaces

- `CanMakePaymentEvent`
  - : The event object for the `canmakepayment` event, fired on a payment app's service worker when it has been successfully registered to signal that it is ready to handle payments.
- `PaymentManager`
  - : Used to manage various aspects of payment app functionality. Accessed via the `ServiceWorkerRegistration.paymentManager` property.
- `PaymentRequestEvent` (experimental)
  - : The event object for the `paymentrequest` event, fired on a payment app's service worker when a payment flow has been initiated on the merchant website via the `PaymentRequest.show()` method.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Web-Based_Payment_Handler_API. Licence: CC BY-SA 2.5, code examples CC0.

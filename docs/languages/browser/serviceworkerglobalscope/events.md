# ServiceWorkerGlobalScope: Events

Listen to this event using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- `activate`
  - : Occurs when a `ServiceWorkerRegistration` acquires a new `ServiceWorkerRegistration.active` worker.
- `backgroundfetchabort` (experimental)
  - : Fired when a [background fetch](https://developer.mozilla.org/en-US/docs/Web/API/Background_Fetch_API) operation has been canceled by the user or the app.
- `backgroundfetchclick` (experimental)
  - : Fired when the user has clicked on the UI for a [background fetch](https://developer.mozilla.org/en-US/docs/Web/API/Background_Fetch_API) operation.
- `backgroundfetchfail` (experimental)
  - : Fired when at least one of the requests in a [background fetch](https://developer.mozilla.org/en-US/docs/Web/API/Background_Fetch_API) operation has failed.
- `backgroundfetchsuccess` (experimental)
  - : Fired when all of the requests in a [background fetch](https://developer.mozilla.org/en-US/docs/Web/API/Background_Fetch_API) operation have succeeded.
- `canmakepayment` (experimental)
  - : Fired on a payment app's service worker to check whether it is ready to handle a payment. Specifically, it is fired when the merchant website calls the `PaymentRequest()` constructor.
- `contentdelete` (experimental)
  - : Occurs when an item is removed from the `ContentIndex`.
- `cookiechange`
  - : Fired when a cookie change has occurred that matches the service worker's cookie change subscription list.
- `fetch`
  - : Occurs when a `fetch()` is called.
- `install`
  - : Occurs when a `ServiceWorkerRegistration` acquires a new `ServiceWorkerRegistration.installing` worker.
- `message`
  - : Occurs when incoming messages are received. Controlled pages can use the `MessagePort.postMessage()` method to send messages to service workers.
- `messageerror`
  - : Occurs when incoming messages can't be deserialized.
- `notificationclick`
  - : Occurs when a user clicks on a displayed notification.
- `notificationclose`
  - : Occurs when a user closes a displayed notification.
- `paymentrequest` (experimental)
  - : Fired on a payment app when a payment flow has been initiated on the merchant website via the `PaymentRequest.show()` method.
- `sync`
  - : Triggered when a call to `SyncManager.register` is made from a service worker client page. The attempt to sync is made either immediately if the network is available or as soon as the network becomes available.
- `periodicsync` (experimental)
  - : Occurs at periodic intervals, which were specified when registering a `PeriodicSyncManager`.
- `push`
  - : Occurs when a server push notification is received.
- `pushsubscriptionchange`
  - : Occurs when a push subscription has been invalidated, or is about to be invalidated (e.g., when a push service sets an expiration time).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ServiceWorkerGlobalScope. Licence: CC BY-SA 2.5, code examples CC0.

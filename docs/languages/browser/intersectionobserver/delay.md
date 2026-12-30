# IntersectionObserver: delay property

The **`delay`** read-only property of the `IntersectionObserver` interface indicates the minimum delay between notifications from this observer.

The delay is used to limit the rate at which notifications should be provided when [tracking visibility](https://developer.mozilla.org/en-US/docs/Web/API/IntersectionObserver/trackVisibility), as this is a computationally intensive operation.
The recommendation when tracking visibility is that you set the delay to the largest tolerable value.

## Value

A positive number in milliseconds.

The value is set using the [`option.delay`](https://developer.mozilla.org/en-US/docs/Web/API/IntersectionObserver/IntersectionObserver#delay) argument to the `IntersectionObserver()` constructor.
The value is clamped to 100 or greater if `trackVisibility` is `true`, but otherwise defaults to 0.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IntersectionObserver/delay. Licence: CC BY-SA 2.5, code examples CC0.

# PerformanceEventTiming: Instance properties

This interface extends the following `PerformanceEntry` properties for event timing performance entry types by qualifying them as follows:

- `PerformanceEntry.duration` (read-only)
  - : Returns a `DOMHighResTimeStamp` representing the time from `startTime` to the next rendering paint (rounded to the nearest 8ms).
- `PerformanceEntry.entryType` (read-only)
  - : Returns `"event"` (for long events) or `"first-input"` (for the first user interaction).
- `PerformanceEntry.name` (read-only)
  - : Returns the associated event's type.
- `PerformanceEntry.startTime` (read-only)
  - : Returns a `DOMHighResTimeStamp` representing the associated event's [`timestamp`](https://developer.mozilla.org/en-US/docs/Web/API/Event/timeStamp) property. This is the time the event was created and can be considered as a proxy for the time the user interaction occurred.

This interface also supports the following properties:

- `PerformanceEventTiming.cancelable` (read-only)
  - : Returns the associated event's [`cancelable`](https://developer.mozilla.org/en-US/docs/Web/API/Event/cancelable) property.
- `PerformanceEventTiming.interactionId` (read-only)
  - : Returns the ID that uniquely identifies the user interaction which triggered the associated event.
- `PerformanceEventTiming.processingStart` (read-only)
  - : Returns a `DOMHighResTimeStamp` representing the time at which event dispatch started. To measure the time between a user action and the time the event handler starts to run, calculate `processingStart-startTime`.
- `PerformanceEventTiming.processingEnd` (read-only)
  - : Returns a `DOMHighResTimeStamp` representing the time at which the event dispatch ended. To measure the time the event handler took to run, calculate `processingEnd-processingStart`.
- `PerformanceEventTiming.target` (read-only)
  - : Returns the associated event's last target, if it is not removed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PerformanceEventTiming. Licence: CC BY-SA 2.5, code examples CC0.

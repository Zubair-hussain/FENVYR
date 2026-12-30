# Temporal.Now.instant()

The **`Temporal.Now.instant()`** static method returns the current time as a `Temporal.Instant` object.

## Syntax

```js
Temporal.Now.instant()
```

### Parameters

None.

### Return value

A `Temporal.Instant` object representing the current time, with potentially [reduced precision](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Now#reduced_time_precision).

## Examples

### Measuring time elapsed

The following example measures two instants in time and calculates the [duration](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration) between them, and gets the total duration in milliseconds:

```js
const start = Temporal.Now.instant();
// Do something that takes time
const end = Temporal.Now.instant();
const duration = end.since(start);
console.log(duration.total("milliseconds"));
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Now/instant. Licence: CC BY-SA 2.5, code examples CC0.

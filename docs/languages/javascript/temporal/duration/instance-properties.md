# Temporal.Duration: Instance properties

These properties are defined on `Temporal.Duration.prototype` and shared by all `Temporal.Duration` instances.

- `Temporal.Duration.prototype.blank`
  - : Returns a boolean that is `true` if this duration represents a zero duration, and `false` otherwise. Equivalent to `duration.sign === 0`.
- `Temporal.Duration.prototype.constructor`
  - : The constructor function that created the instance object. For `Temporal.Duration` instances, the initial value is the `Temporal.Duration()` constructor.
- `Temporal.Duration.prototype.days`
  - : Returns an integer representing the number of days in the duration.
- `Temporal.Duration.prototype.hours`
  - : Returns an integer representing the number of hours in the duration.
- `Temporal.Duration.prototype.microseconds`
  - : Returns an integer representing the number of microseconds in the duration.
- `Temporal.Duration.prototype.milliseconds`
  - : Returns an integer representing the number of milliseconds in the duration.
- `Temporal.Duration.prototype.minutes`
  - : Returns an integer representing the number of minutes in the duration.
- `Temporal.Duration.prototype.months`
  - : Returns an integer representing the number of months in the duration.
- `Temporal.Duration.prototype.nanoseconds`
  - : Returns an integer representing the number of nanoseconds in the duration.
- `Temporal.Duration.prototype.seconds`
  - : Returns an integer representing the number of seconds in the duration.
- `Temporal.Duration.prototype.sign`
  - : Returns `1` if this duration is positive, `-1` if negative, and `0` if zero.
- `Temporal.Duration.prototype.weeks`
  - : Returns an integer representing the number of weeks in the duration.
- `Temporal.Duration.prototype.years`
  - : Returns an integer representing the number of years in the duration.
- `Temporal.Duration.prototype[Symbol.toStringTag]`
  - : The initial value of the [`[Symbol.toStringTag]`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/toStringTag) property is the string `"Temporal.Duration"`. This property is used in `Object.prototype.toString()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration. Licence: CC BY-SA 2.5, code examples CC0.

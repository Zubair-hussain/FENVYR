# Representing dates & times: Deriving new times

So far, we've used dates to create an instant or a plain date-time (to various degrees of precision), store it in a variable, and display it to the user. The `Temporal` API can also derive new instants or plain date-times using arithmetic. We've already shown `compare()`, `add()`/`subtract()`, `since()`/`until()`, etc.; let's properly introduce the arithmetic methods on each `Temporal` object.

<table>
<thead>
<tr>
<td></td>
<th><code>Instant</code></th>
<th><code>ZonedDateTime</code></th>
<th><code>PlainDateTime</code></th>
<th><code>PlainDate</code></th>
<th><code>PlainTime</code></th>
<th><code>PlainYearMonth</code></th>
<th><code>PlainMonthDay</code></th>
</tr>
</thead>
<tbody>
<tr>
<th>Arithmetic</th>
<td>`add()`<br>`subtract()`<br>`since()`<br>`until()`</td>
<td>`add()`<br>`subtract()`<br>`since()`<br>`until()`</td>
<td>`add()`<br>`subtract()`<br>`since()`<br>`until()`</td>
<td>`add()`<br>`subtract()`<br>`since()`<br>`until()`</td>
<td>`add()`<br>`subtract()`<br>`since()`<br>`until()`</td>
<td>`add()`<br>`subtract()`<br>`since()`<br>`until()`</td>
<td>N/A</td>
</tr>
<tr>
<th>Rounding</th>
<td>`round()`</td>
<td>`round()`</td>
<td>`round()`</td>
<td>N/A</td>
<td>`round()`</td>
<td>N/A</td>
<td>N/A</td>
</tr>
<tr>
<th>Comparison</th>
<td>`equals()`<br>`Instant.compare()`</td>
<td>`equals()`<br>`ZonedDateTime.compare()`</td>
<td>`equals()`<br>`PlainDateTime.compare()`</td>
<td>`equals()`<br>`PlainDate.compare()`</td>
<td>`equals()`<br>`PlainTime.compare()`</td>
<td>`equals()`<br>`PlainYearMonth.compare()`</td>
<td>`equals()`</td>
</tr>
</tbody>
</table>

Addition and subtraction involve another object, `Temporal.Duration`, representing the difference between two times. Its interface is relatively straightforward: it stores the number of `years`, `months`, `days`, etc., all the way to `nanoseconds`. It can be either positive or negative. You can combine it with other times or durations:

- <code>duration1.<a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration/add">add</a>(duration2)</code>, <code>duration1.<a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/Duration/subtract">subtract</a>(duration2)</code>: Calculate new durations
- <code>time.<a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/ZonedDateTime/add">add</a>(duration)</code>, <code>time.<a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/ZonedDateTime/subtract">subtract</a>(duration)</code>: Calculate new times (we show `ZonedDateTime` examples, but other time classes like `PlainDateTime` work similarly)
- <code>time1.<a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/ZonedDateTime/since">since</a>(time2)</code>, <code>time1.<a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/ZonedDateTime/until">until</a>(time2)</code>: Calculate new durations (we show `ZonedDateTime` examples, but other time classes like `PlainDateTime` work similarly)

> [!NOTE]
> You can't do arithmetic with `PlainMonthDay` objects because they represent recurring dates, not a unique date/time.

For example, you can calculate the difference between two zoned date-times using `since()` and `until()`, which both give you `Temporal.Duration` objects. By default, the duration only uses units of hours or smaller:

```js
const mdnCreation = Temporal.ZonedDateTime.from(
  "2020-09-15T11:43:01-04:00[America/New_York]",
);
const bastilleFall = Temporal.ZonedDateTime.from(
  "1789-07-14T17:00:00Z[Europe/Paris]",
);

const timeDiff = mdnCreation.since(bastilleFall);
console.log(
  `mdn/content was created ${timeDiff.toLocaleString("en-US")} after the fall of the Bastille!`,
);
// mdn/content was created 2,026,414 hr, 43 min, 1 sec after the fall of the Bastille!

const timeDiff2 = bastilleFall.until(mdnCreation);
console.log(Temporal.Duration.compare(timeDiff, timeDiff2)); // 0 (equal)
```

Be aware that different `Temporal` classes have different restrictions on the durations they can process. For example, `Instant` has no calendar, so it cannot process calendar duration units like months; it also has no time zone, so it cannot process day units (because they may not be 24 hours long during offset transitions). `PlainYearMonth` is only accurate to whole months; durations less than a month are rounded off.

You can compare two times using the static `compare()` method, for example `Temporal.ZonedDateTime.compare(a, b)`. This method returns a number with the same sign as `a.epochNanoseconds - b.epochNanoseconds`:

```js
if (Temporal.ZonedDateTime.compare(mdnCreation, bastilleFall) > 0) {
  console.log("mdn/content was created after the fall of the Bastille!");
} else {
  console.log(
    "What...? mdn/content is at least as old as the fall of the Bastille!",
  );
}
```

> [!NOTE]
> `PlainMonthDay` objects are also not orderable.

Alternatively, you can use the `equals()` method to test if two objects store the same underlying data (this is stricter than just testing that they represent the same date/time). For `ZonedDateTime`, this requires their time zones and calendars to match; to compare only their instants, use `Temporal.ZonedDateTime.compare(a, b) === 0`.

```js
if (mdnCreation.equals(bastilleFall)) {
  // This won't execute, because the ZDTs both represent different instants
  // and have different time zone IDs
  console.log(
    "mdn/content was created at the exact same instant as the fall of the Bastille!",
  );
}
```

Finally, for objects carrying time components (`Instant`, `ZonedDateTime`, `PlainDateTime`, `PlainTime`), the `round()` method allows you to round off time units:

```js
const mdnCreationHour = mdnCreation.round({ smallestUnit: "hours" });
console.log(
  `mdn/content was created at approximately ${mdnCreationHour.toLocaleString("en-US")}`,
);
// mdn/content was created at approximately 9/15/2020, 12:00:00 PM EDT
```

All `Temporal` objects are immutable, so the same object always has the exact same underlying data. If you want to replace a single component or change the calendar or time zone, each class provides "with" methods to create new objects.

```js
const mdnCreationNoon = mdnCreation.with({ hour: 12, minute: 0, second: 0 });
const mdnCreationChi = mdnCreation.withCalendar("chinese");
const mdnCreationParis = mdnCreation.withTimeZone("Europe/Paris");
```

> [!NOTE]
> If you can, prefer using arithmetic methods like `add()`/`subtract()` instead of manually setting components. This avoids dealing with overflows, time zone transitions, etc.

### The Temporal.Now object

We've already shown `Temporal.Now.timeZoneId()`, which gives you the time zone ID of the current environment. You can also get the current time in various forms:

| Method                                        | Type                                 |
| --------------------------------------------- | ------------------------------------ |
| `Temporal.Now.instant()`          | `Temporal.Instant`       |
| `Temporal.Now.zonedDateTimeISO()` | `Temporal.ZonedDateTime` |
| `Temporal.Now.plainDateTimeISO()` | `Temporal.PlainDateTime` |
| `Temporal.Now.plainDateISO()`     | `Temporal.PlainDate`     |
| `Temporal.Now.plainTimeISO()`     | `Temporal.PlainTime`     |

For example, you can get the current time in Paris, regardless of what time zone your system is in:

```js
const parisNow = Temporal.Now.zonedDateTimeISO("Europe/Paris");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Representing_dates_times. Licence: CC BY-SA 2.5, code examples CC0.

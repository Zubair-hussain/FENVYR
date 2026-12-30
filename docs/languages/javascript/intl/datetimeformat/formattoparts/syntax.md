# Intl.DateTimeFormat.prototype.formatToParts(): Syntax

```js
formatToParts(date)
```

### Parameters

- `date` (optional)
  - : The date to format. Can be a `Date` or `Temporal.PlainDateTime` object. Additionally can be a `Temporal.PlainTime`, `Temporal.PlainDate`, `Temporal.PlainYearMonth`, or `Temporal.PlainMonthDay` object if the `DateTimeFormat` object was configured to print at least one relevant part of the date.

    > [!NOTE]
    > A `Temporal.ZonedDateTime` object will always throw a `TypeError`; use `Temporal.ZonedDateTime.prototype.toLocaleString()` or convert it to a `Temporal.PlainDateTime` object instead.

    Omitting it results in formatting the current date (as returned by `Date.now()`), which could be slightly confusing, so it is advisable to always explicitly pass a date.

### Return value

An `Array` of objects containing the formatted date in parts. Each object has two properties, `type` and `value`, each containing a string. The string concatenation of `value`, in the order provided, will result in the same string as `format()`. The `type` may be one of the [date-time components](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/DateTimeFormat/DateTimeFormat#date-time_component_options):

- `weekday`
  - : For example `"T"`, `"Tuesday"`, or `"Dienstag"`.
- `era`
  - : For example `"BC"` or `"AD"`.
- `year`
  - : For example `"2012"` or `"96"`.
- `month`
  - : For example `"12"` or `"January"`.
- `day`
  - : For example `"17"`.
- `dayPeriod`
  - : For example `"AM"`, `"PM"`, `"in the morning"`, or `"noon"`.
- `hour`
  - : For example `"3"` or `"03"`.
- `minute`
  - : For example `"00"`.
- `second`
  - : For example `"07"` or `"42"`.
- `fractionalSecond`
  - : For example `"0"`, `"00"`, or `"000"`.
- `timeZoneName`
  - : For example `"UTC"`, `"CET"`, or `"Central European Time"`.

The `type` may also be one of the following:

- `literal`
  - : Any string that's a part of the format pattern and not influenced by the `date`; for example `"/"`, `", "`, `"o'clock"`, `"de"`, `" "`, etc.
- `relatedYear`
  - : A 4-digit Gregorian year, in the event that the calendar's representation would be a `yearName` instead of a year; for example `"2019"`. See [named years](#named_years) for more details.
- `yearName`
  - : The name given to the year, usually in calendars without the concept of continuous years; for example `"geng-zi"`.
- `unknown`
  - : Reserved for any token that's not recognized as any of the above; should be rarely encountered.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/DateTimeFormat/formatToParts. Licence: CC BY-SA 2.5, code examples CC0.

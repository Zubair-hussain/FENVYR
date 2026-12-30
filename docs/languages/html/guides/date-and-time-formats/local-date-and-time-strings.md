# Using date and time formats in HTML: Local date and time strings

A valid [`datetime-local`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/datetime-local) string consists of a `date` string and a `time` string concatenated together with either the letter `T` or a space character separating them. No information about the time zone is included in the string; the date and time is presumed to be in the user's local time zone.

When you set the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) of a `datetime-local` input, the string is **normalized** into a standard form. Normalized `datetime` strings always use the letter `T` to separate the date and the time, and the time portion of the string is as short as possible. This is done by leaving out the seconds component if its value is `:00`.

<table class="standard-table">
  <caption>
    Examples of valid
    <code>datetime-local</code>
    strings
  </caption>
  <thead>
    <tr>
      <th scope="col">Date/time string</th>
      <th scope="col">Normalized date/time string</th>
      <th scope="col">Actual date and time</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>1986-01-28T11:38:00.01</code></td>
      <td><code>1986-01-28T11:38:00.01</code></td>
      <td>January 28, 1986 at 11:38:00.01 AM</td>
    </tr>
    <tr>
      <td><code>1986-01-28 11:38:00.010</code></td>
      <td>
        <p><code>1986-01-28T11:38:00.01</code></p>
        <p>
          Note that after normalization, this is the same string as the previous
          <code>datetime-local</code> string. The space has been replaced with
          the <code>T</code> character and the trailing zero in the fraction
          of a second has been removed to make the string as short as possible.
        </p>
      </td>
      <td>January 28, 1986 at 11:38:00.01 AM</td>
    </tr>
    <tr>
      <td><code>0170-07-31T22:00:00</code></td>
      <td>
        <p><code>0170-07-31T22:00</code></p>
        <p>
          Note that the normalized form of this date drops the
          <code>:00</code> indicating the number of seconds to be zero,
          because the seconds are optional when zero, and the normalized string
          minimizes the length of the string.
        </p>
      </td>
      <td>July 31, 170 at 10:00 PM</td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Date_and_time_formats. Licence: CC BY-SA 2.5, code examples CC0.

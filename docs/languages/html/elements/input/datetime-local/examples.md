# `<input type="datetime-local">` HTML attribute value: Examples

### Basic uses of datetime-local

The most basic use of `<input type="datetime-local">` involves a basic `<input>` and `<label>` element combination, as seen below:

```html
<label for="party">Enter a date and time for your party booking:</label>
<input id="party" type="datetime-local" name="party-date" />
```

### Setting maximum and minimum dates and times

You can use the [`min`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#min) and [`max`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#max) attributes to restrict the dates/times that can be chosen by the user. In the following example, we are setting a minimum datetime of `2025-06-01T08:30` and a maximum datetime of `2025-06-30T16:30`:

```html
<label for="party">Enter a date and time for your party booking:</label>
<input
  id="party"
  type="datetime-local"
  name="party-date"
  min="2025-06-01T08:30"
  max="2025-06-30T16:30" />
```

Only days in June 2025 can be selected. Depending on what browser you are using, times outside the specified values might not be selectable. In other browsers, invalid dates and times are selectable but will match `:invalid` and `:out-of-range` and will fail [validation](#validation).

In some browsers (Safari), the date picker will appear to allow any date, but the value will be clamped to the valid range when a date is selected.

The valid range included all times between the `min` and `max` values; the time of day is only constrained on the first and last dates in the range.

> [!NOTE]
> You should be able to use the [`step`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#step) attribute to vary the number of days jumped each time the date is incremented (e.g., maybe you only want to make Saturdays selectable). However, this does not seem to work effectively in any implementation at the time of writing.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/datetime-local. Licence: CC BY-SA 2.5, code examples CC0.

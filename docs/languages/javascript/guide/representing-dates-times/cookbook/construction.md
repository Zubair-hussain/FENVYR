# Temporal cookbook: Construction

### Calendar input element

You can use `Temporal` objects to set properties on a calendar control. Here is an example using an HTML `<input type="date">` element with any day beyond "today" disabled and not selectable.

(To get a `Temporal` object back out of the calendar control, see the [Future Date](#how_many_days_until_a_future_date) example.)

```html
<input type="date" id="calendar-input" />
```

```js
const datePicker = document.getElementById("calendar-input");
const today = Temporal.Now.plainDateISO();
datePicker.max = today;
datePicker.value = today;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Representing_dates_times/Cookbook. Licence: CC BY-SA 2.5, code examples CC0.

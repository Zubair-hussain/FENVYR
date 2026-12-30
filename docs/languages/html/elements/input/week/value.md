# `<input type="week">` HTML attribute value: Value

A string representing the value of the week/year entered into the input. The format of the date and time value used by this input type is described in [Week strings](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Date_and_time_formats#week_strings).

You can set a default value for the input by including a value inside the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) attribute, like so:

```html
<label for="week">What week would you like to start?</label>
<input id="week" type="week" name="week" value="2017-W01" />
```

One thing to note is that the displayed format may differ from the actual `value`, which is always formatted `yyyy-Www`. When the above value is submitted to the server, for example, browsers may display it as `Week 01, 2017`, but the submitted value will always look like `week=2017-W01`.

You can also get and set the value in JavaScript using the input element's `value` property, for example:

```js
const weekControl = document.querySelector('input[type="week"]');
weekControl.value = "2017-W45";
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/week. Licence: CC BY-SA 2.5, code examples CC0.

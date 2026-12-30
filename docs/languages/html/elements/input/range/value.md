# `<input type="range">` HTML attribute value: Value

The value of an `<input type="range">` element is set using the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) attribute which accepts a string representing the selected number. The value is never an empty string (`""`). The default value is halfway between the specified minimum and maximum—unless the maximum is actually less than the minimum, in which case the default is set to the value of the `min` attribute. The algorithm for determining the default value is:

```js
defaultValue =
  rangeElem.max < rangeElem.min
    ? rangeElem.min
    : rangeElem.min + (rangeElem.max - rangeElem.min) / 2;
```

If an attempt is made to set the value lower than the minimum, it is set to the minimum. Similarly, an attempt to set the value higher than the maximum results in it being set to the maximum.

### Validation

There is no pattern validation available; however, the following forms of automatic validation are performed:

- If the [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#value) is set to something which can't be converted into a valid floating-point number, validation fails because the input is suffering from a bad input.
- The value won't be less than [`min`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#min). The default is 0.
- The value won't be greater than [`max`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#max). The default is 100.
- The value will be a multiple of [`step`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#step). The default is 1.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/range. Licence: CC BY-SA 2.5, code examples CC0.

# Element: scrollHeight property: Problems and solutions

### Determine if an element has been totally scrolled

`scrollTop` is a non-rounded number, while `scrollHeight` and `clientHeight` are rounded — so the only way to determine if the scroll area is scrolled to the bottom is by seeing if the scroll amount is close enough to some threshold (in this example `1`):

```js
Math.abs(element.scrollHeight - element.clientHeight - element.scrollTop) <= 1;
```

The following will _not_ work all the time because `scrollTop` can contain decimals:

```js
element.scrollHeight - Math.abs(element.scrollTop) === element.clientHeight;
```

### Determine if the content of an element is overflowing

This function returns a boolean value indicating if the content of an element is overflowing its bounds:

```js
function isOverflowing(element) {
  return element.scrollHeight > element.clientHeight;
}
```

Then, you may want to check if it's scrollable in this case:

```js
function isScrollable(element) {
  return (
    isOverflowing(element) &&
    ["scroll", "auto"].includes(window.getComputedStyle(element).overflowY)
  );
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/scrollHeight. Licence: CC BY-SA 2.5, code examples CC0.

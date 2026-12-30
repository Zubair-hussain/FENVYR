# `<input type="week">` HTML attribute value: Using week inputs

Week inputs sound convenient at first glance, since they provide an easy UI for choosing weeks, and they normalize the data format sent to the server, regardless of the user's browser or locale. However, there are issues with `<input type="week">` because browser support is not guaranteed across all browsers.

We'll look at basic and more complex uses of `<input type="week">`, then offer advice on mitigating the browser support issue later on (see [Handling browser support](#handling_browser_support)).

### Basic uses of week

The most basic use of `<input type="week">` involves a basic `<input>` and `<label>` element combination, as seen below:

```html
<label for="week">What week would you like to start?</label>
<input id="week" type="week" name="week" />
```

### Controlling input size

`<input type="week">` doesn't support form sizing attributes such as [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#size). You'll have to resort to [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) for sizing needs.

### Using the step attribute

You should be able to use the [`step`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#step) attribute to vary the number of weeks jumped whenever they are incremented or decremented, however it doesn't seem to have any effect on supporting browsers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/week. Licence: CC BY-SA 2.5, code examples CC0.

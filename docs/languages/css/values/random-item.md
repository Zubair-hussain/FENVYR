# `random-item()` CSS function

> This is experimental.

The **`random-item()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) picks one value at random from a list of values, and uses it in a property value.

```html
<div class="box"></div>
<div class="box"></div>
<div class="box"></div>
<div class="box"></div>
```

```css
body {
  display: flex;
  gap: 1rem;
}

.box {
  width: 60px;
  height: 60px;
  background-color: random-item(
    auto,
    tomato,
    gold,
    mediumseagreen,
    royalblue,
    orchid
  );
}

@supports not (color: random-item(auto, red, blue)) {
  body::before {
    content: "Your browser doesn't support the random-item() function.";
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/random-item. Licence: CC BY-SA 2.5, code examples CC0.

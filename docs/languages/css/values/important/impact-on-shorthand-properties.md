# `!important` CSS keyword: Impact on shorthand properties

Declaring a shorthand property with `!important` sets all of sub-properties as important. The two following selector style blocks are equivalent:

```css
p {
  background: blue !important;
}

p {
  background-image: none !important;
  background-position: 0 0 !important;
  background-size: auto auto !important;
  background-repeat: repeat !important;
  background-origin: padding-box !important;
  background-clip: border-box !important;
  background-attachment: scroll !important;
  background-color: blue !important;
}
```

This example shows one of the several reasons avoiding the important flag is generally recommended.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/important. Licence: CC BY-SA 2.5, code examples CC0.

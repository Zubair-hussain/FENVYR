# Creating an irregular nav menu with border-shape: Setting the basic page styles

The basic page setup styles are as follows. We apply some rudimentary font styles, use `height` to cause the `<body>` to fill the viewport, and use [flexbox](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout/Flexbox) to place the nav menu in the center of the screen.

```css
* {
  box-sizing: border-box;
}

html {
  height: 100%;
  font-family: "Helvetica", "Arial";
  font-size: 1.2rem;
}

body {
  margin: 0;
  height: inherit;
  display: flex;
  justify-content: center;
  align-items: center;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Borders_and_box_decorations/Border_shape_nav_menu. Licence: CC BY-SA 2.5, code examples CC0.

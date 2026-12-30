# Creating an irregular nav menu with border-shape: Applying the general nav styles

First, we style the `<ul>` by removing the default `list-style-type` and `padding` and setting a `display` value of `flex` to lay out the contained `<li>` elements in a row. We then set a `gap` value of `0` and apply a `transition`, so that when the `<ul>` state changes, a change in the `gap` value animates smoothly.

```css
ul {
  list-style-type: none;
  padding: 0;
  display: flex;
  gap: 0;
  transition: gap 0.6s;
}
```

Next, we style the `<li>` elements. We want each nav item to be square, so we set an equal `width` and `height`.

```css
li {
  width: 160px;
  height: 160px;
}
```

Next, we style the `<a>` elements inside the list items. We start by removing the default `text-decoration` and setting the `color` to `black`. We then set a `width` and `height` of `100%` to make the `<a>` elements fill the full area of the `<li>` elements, then use [flexbox](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout/Flexbox) to center their text horizontally and vertically.

We then set `box-shadow` and `text-shadow` properties on the links, plus a `transition` so that any property value changes are animated smoothly when the element's state changes.

```css
a {
  text-decoration: none;
  color: black;
  width: 100%;
  height: 100%;
  display: flex;
  justify-content: center;
  align-items: center;

  box-shadow:
    2px 0px 2px rgb(0 0 0 / 0.5),
    inset 3px 3px 3px rgb(255 255 255 / 0.5);
  text-shadow: 1px 1px 1px rgb(0 0 0 / 0.5);
  transition: all 0.6s;
}
```

We then give each jigsaw piece a different color:

```css
li:nth-child(1) a {
  background-color: #2de1fc;
}

li:nth-child(2) a {
  background-color: #2afc98;
}

li:nth-child(3) a {
  background-color: #09e85e;
}

li:nth-child(4) a {
  background-color: #16c172;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Borders_and_box_decorations/Border_shape_nav_menu. Licence: CC BY-SA 2.5, code examples CC0.

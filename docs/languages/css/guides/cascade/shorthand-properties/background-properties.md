# Shorthand properties: Background properties

Consider a background with the following properties

```css
background-color: black;
background-image: url("images/bg.gif");
background-repeat: no-repeat;
background-position: left top;
```

These four declarations can be shortened to just one:

```css
background: black url("images/bg.gif") no-repeat left top;
```

(The shorthand form is actually the equivalent of the longhand properties above plus `background-attachment: scroll` and, in CSS3, some additional properties.)

See `background` for more detailed information, including CSS3 properties.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Cascade/Shorthand_properties. Licence: CC BY-SA 2.5, code examples CC0.

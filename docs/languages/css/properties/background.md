# `background` CSS property

The **`background`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property sets all background style properties at once, such as color, image, origin, size, and repeat method.

```css
background: green;
```

```css
background: content-box radial-gradient(crimson, skyblue);
```

```css
background: no-repeat url("/shared-assets/images/examples/lizard.png");
```

```css
background: left 5% / 15% 60% repeat-x
  url("/shared-assets/images/examples/star.png");
```

```css
background:
  center / contain no-repeat
    url("/shared-assets/images/examples/firefox-logo.svg"),
  #eeeeee 35% url("/shared-assets/images/examples/lizard.png");
```

```html
<section id="default-example">
  <div id="example-element"></div>
</section>
```

```css
#example-element {
  min-width: 100%;
  min-height: 100%;
  padding: 10%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/background. Licence: CC BY-SA 2.5, code examples CC0.

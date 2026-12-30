# `background-repeat` CSS property

The **`background-repeat`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property sets how background images are repeated. A background image can be repeated along the horizontal and vertical axes, or not repeated at all.

```css
background-repeat: repeat-x;
```

```css
background-repeat: repeat;
```

```css
background-repeat: space;
```

```css
background-repeat: round;
```

```css
background-repeat: no-repeat;
```

```css
background-repeat: space repeat;
```

```html
<section id="default-example">
  <div id="example-element"></div>
</section>
```

```css
#example-element {
  background: #cccccc url("/shared-assets/images/examples/moon.jpg") center /
    120px;
  min-width: 100%;
  min-height: 100%;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/background-repeat. Licence: CC BY-SA 2.5, code examples CC0.

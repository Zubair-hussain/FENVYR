# `animation` CSS property

The **`animation`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property applies an animation between styles. It is a shorthand for `animation-name`, `animation-duration`, `animation-timing-function`, `animation-delay`, `animation-iteration-count`, `animation-direction`, `animation-fill-mode`, `animation-play-state`, and `animation-timeline`.

```css
animation: 3s ease-in 1s infinite reverse both running slide-in;
```

```css
animation: 3s linear 1s infinite running slide-in;
```

```css
animation: 3s linear 1s infinite alternate slide-in;
```

```css
animation: 0.5s linear 1s infinite alternate slide-in;
```

```html
<section class="flex-column" id="default-example">
  <div id="example-element"></div>
</section>
```

```css
#example-element {
  background-color: #1766aa;
  margin: 20px;
  border: 5px solid #333333;
  width: 150px;
  height: 150px;
  border-radius: 50%;
}

@keyframes slide-in {
  from {
    margin-left: -20%;
  }
  to {
    margin-left: 100%;
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/animation. Licence: CC BY-SA 2.5, code examples CC0.

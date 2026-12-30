# `border-radius` CSS property

The **`border-radius`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property rounds the corners of an element's outer border edge. You can set a single radius to make circular corners, or two radii to make elliptical corners.

```css
border-radius: 30px;
```

```css
border-radius: 25% 10%;
```

```css
border-radius: 10% 30% 50% 70%;
```

```css
border-radius: 10% / 50%;
```

```css
border-radius: 10px 100px / 120px;
```

```css
border-radius: 50% 20% / 10% 40%;
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    This is a box with rounded corners.
  </div>
</section>
```

```css
#example-element {
  width: 80%;
  height: 80%;
  display: flex;
  justify-content: center;
  flex-direction: column;
  background-color: #5b6dcd;
  color: white;
  padding: 10px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-radius. Licence: CC BY-SA 2.5, code examples CC0.

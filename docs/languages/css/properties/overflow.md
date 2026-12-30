# `overflow` CSS property

The **`overflow`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [shorthand](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Shorthand_properties) property sets the desired behavior when content does not fit in the element's padding box (overflows) in the horizontal and/or vertical direction.

```css
overflow: visible;
```

```css
overflow: hidden;
```

```css
overflow: clip;
```

```css
overflow: scroll;
```

```css
overflow: auto;
```

```html
<section class="default-example" id="default-example">
  <p id="example-element">
    Michaelmas term lately over, and the Lord Chancellor sitting in Lincoln's
    Inn Hall. Implacable November weather. As much mud in the streets as if the
    waters had but newly retired from the face of the earth.
  </p>
</section>
```

```css
#example-element {
  width: 15em;
  height: 9em;
  border: medium dotted;
  padding: 0.75em;
  text-align: left;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/overflow. Licence: CC BY-SA 2.5, code examples CC0.

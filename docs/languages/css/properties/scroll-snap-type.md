# `scroll-snap-type` CSS property

The **`scroll-snap-type`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property is set on a scroll container, opting it into scroll snapping by setting the direction and strictness of snap point enforcement within the [snap port](https://developer.mozilla.org/en-US/docs/Glossary/Scroll_snap#snapport).

```css
scroll-snap-type: none;
```

```css
scroll-snap-type: x mandatory;
```

```css
scroll-snap-type: x proximity;
```

```html
<section class="default-example" id="default-example">
  <div id="example-element">
    <div>1</div>
    <div>2</div>
    <div>3</div>
  </div>
  <div class="info">Scroll »</div>
</section>
```

```css
.default-example {
  flex-wrap: wrap;
}

.default-example .info {
  width: 100%;
  padding: 0.5em 0;
  font-size: 90%;
}

#example-element {
  text-align: left;
  width: 250px;
  height: 250px;
  overflow-x: scroll;
  display: flex;
  box-sizing: border-box;
  border: 1px solid black;
}

#example-element > div {
  flex: 0 0 250px;
  width: 250px;
  background-color: rebeccapurple;
  color: white;
  font-size: 30px;
  display: flex;
  align-items: center;
  justify-content: center;
  scroll-snap-align: start;
}

#example-element > div:nth-child(even) {
  background-color: white;
  color: rebeccapurple;
}
```

If the content in the scroll port changes — for example, if content is added, moved, deleted, or resized — the scroll container will re-snap to the previously snapped content if that content is still present.

If the value of a scroll snap-related property, such as `scroll-snap-type` or `scroll-margin`, is changed, the scroll container will re-snap based on the current value of `scroll-snap-type`.

Specifying any precise animations or physics used to enforce those snap points is not covered by this property but instead left up to the user agent.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/scroll-snap-type. Licence: CC BY-SA 2.5, code examples CC0.

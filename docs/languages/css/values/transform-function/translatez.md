# `translateZ()` CSS function

The **`translateZ()`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) repositions an element along the z-axis in 3D space, i.e.,
closer to or farther away from the viewer. Its result is a `&lt;transform-function&gt;` data type.

```css
transform: translateZ(0);
```

```css
transform: translateZ(42px);
```

```css
transform: translateZ(-9.7rem);
```

```css
transform: translateZ(-3ch);
```

```html
<section class="default-example" id="default-example">
  <div class="transition-all" id="example-element">
    <div class="face front">1</div>
    <div class="face back">2</div>
    <div class="face right">3</div>
    <div class="face left">4</div>
    <div class="face top">5</div>
    <div class="face bottom">6</div>
  </div>
</section>
```

```css
#default-example {
  background: linear-gradient(skyblue, khaki);
  perspective: 800px;
  perspective-origin: 150% 150%;
}

#example-element {
  width: 100px;
  height: 100px;
  perspective: 550px;
  transform-style: preserve-3d;
}

.face {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  position: absolute;
  backface-visibility: inherit;
  font-size: 60px;
  color: white;
}

.front {
  background: rgb(90 90 90 / 0.7);
  transform: translateZ(50px);
}

.back {
  background: rgb(0 210 0 / 0.7);
  transform: rotateY(180deg) translateZ(50px);
}

.right {
  background: rgb(210 0 0 / 0.7);
  transform: rotateY(90deg) translateZ(50px);
}

.left {
  background: rgb(0 0 210 / 0.7);
  transform: rotateY(-90deg) translateZ(50px);
}

.top {
  background: rgb(210 210 0 / 0.7);
  transform: rotateX(90deg) translateZ(50px);
}

.bottom {
  background: rgb(210 0 210 / 0.7);
  transform: rotateX(-90deg) translateZ(50px);
}
```

This transformation is defined by a `&lt;length&gt;` which specifies how far inward or outward the
element or elements move.

In the above interactive examples, [`perspective: 550px;`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/perspective) (to
create a 3D space) and [`transform-style: preserve-3d;`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/transform-style)
(so the children, the 6 sides of the cube, are also positioned in the 3D space), have been set on the cube.

> [!NOTE]
> `translateZ(tz)` is equivalent to
> `translate3d(0, 0, tz)`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/transform-function/translateZ. Licence: CC BY-SA 2.5, code examples CC0.

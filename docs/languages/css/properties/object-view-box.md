# `object-view-box` CSS property

The **`object-view-box`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) property defines a rectangle as a viewable area (viewbox) within a replaced element, enabling the content of the replaced element to be zoomed or panned. It works similarly to the SVG `viewBox` attribute.

```css
object-view-box: inset(0 0);
```

```css
object-view-box: inset(20%);
```

```css
object-view-box: xywh(95px 20px 60px 60px);
```

```css
object-view-box: rect(110px 120px 200px 45px);
```

```css
object-view-box: none;
```

```html
<section id="default-example">
  <img
    class="transition-all"
    id="example-element"
    src="/shared-assets/images/examples/plumeria-146x200.jpg"
    alt="A close-up of red flowers and buds on a branch." />
</section>
```

```css
#example-element {
  height: 100%;
  width: 100%;
  border: 2px dotted #888888;
}

@supports not (object-view-box: none) {
  body::before {
    content: "Your browser does not support the 'object-view-box' property.";
    color: black;
    background-color: #ffcd33;
    display: block;
    width: 100%;
    text-align: center;
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/object-view-box. Licence: CC BY-SA 2.5, code examples CC0.

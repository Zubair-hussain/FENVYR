# Understanding z-index: Default layering behavior

To stack the elements, we can [position](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/position#types_of_positioning) them.
If we use absolute positioning to place them in (almost) the same spot, the default stacking order follows the source order: the first element in the HTML appears at the bottom layer and the last element appears at the top layer.

```css
div {
  position: absolute;
}

#div1 {
  top: 0;
  left: 0;
}

#div2 {
  top: 10px;
  left: 10px;
}

#div3 {
  top: 20px;
  left: 20px;
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Positioned_layout/Understanding_z-index. Licence: CC BY-SA 2.5, code examples CC0.

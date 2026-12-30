# Aligning items in a flex container: Using alignment in flexbox

Flexbox provides several properties to control alignment and spacing, with `align-items` and `justify-content` being fundamental for centering elements. To center an element, we use the `align-items` property to align the item on the cross axis, which in this case is the [block axis](https://developer.mozilla.org/en-US/docs/Glossary/Flow_relative_values) running vertically. We use `justify-content` to align the item on the main axis, which in this case is the inline axis running horizontally.

![The cross axis is the vertical axis and the main axis is the horizontal axis.](align1.png)

Change the size of the container or nested element in the code example below. The nested element always remains centered.

```html
<div class="box">
  <div></div>
</div>
```

```css
.box {
  display: flex;
  align-items: center;
  justify-content: center;
  border: 2px dotted rgb(96 139 168);
}

.box div {
  width: 100px;
  height: 100px;
  border: 2px solid rgb(96 139 168);
  border-radius: 5px;
  background-color: rgb(96 139 168 / 0.2);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Flexible_box_layout/Aligning_items. Licence: CC BY-SA 2.5, code examples CC0.

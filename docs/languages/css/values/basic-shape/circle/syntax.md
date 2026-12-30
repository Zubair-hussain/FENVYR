# `circle()` CSS function: Syntax

```css
shape-outside: circle(50%);
clip-path: circle(6rem at 12rem 8rem);
border-shape: circle(60%);
```

### Values

- `<shape-radius>`
  - : This may be a `length`, a `percentage`, or any of the following keyword values:
    - `closest-side`
      - : The radius is the length from the center of the circle to the closest side of the reference box, so that the circle's boundary just touches that side.
    - `farthest-side`
      - : The radius is the length from the center of the circle to the farthest side of the reference box, so that the circle's boundary just touches that side.
    - `closest-corner`
      - : The radius is the length from the center of the circle to the closest corner of the reference box, so that the circle's boundary passes through that corner.
    - `farthest-corner`
      - : The radius is the length from the center of the circle to the farthest corner of the reference box, so that the circle's boundary passes through that corner.

- `<position>`
  - : Moves the center of the circle. May be a `length`, or a `percentage`, or a value such as `left`. The `<position>` value defaults to center if omitted.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/circle. Licence: CC BY-SA 2.5, code examples CC0.

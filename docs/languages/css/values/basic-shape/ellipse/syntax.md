# `ellipse()` CSS function: Syntax

```css
shape-outside: ellipse(40% 50% at left);
shape-outside: ellipse(closest-side farthest-side at 30%);
border-shape: ellipse(50% 40%);
```

An ellipse is essentially a squashed circle and so `ellipse()` acts in a very similar way to `circle()` except that we have to specify two radii x and y.

### Values

- `<shape-radius>`
  - : Two radii, x and y, in that order. These may be a `length`, a `percentage`, or any of the following keyword values:
    - `closest-side`
      - : The radius is the length from the center of the ellipse to the closest side of the reference box in the given radius direction, so that the ellipse's boundary just touches that side.
    - `farthest-side`
      - : The radius is the length from the center of the ellipse to the farthest side of the reference box in the given radius direction, so that the ellipse's boundary just touches that side.
    - `closest-corner`
      - : The radius is the length from the center of the ellipse to the closest corner of the reference box in the given radius direction.
    - `farthest-corner`
      - : The radius is the length from the center of the ellipse to the farthest corner of the reference box in the given radius direction.

- `<position>`
  - : Moves the center of the ellipse. May be a `length`, or a `percentage`, or a value such as `left`. The `<position>` value defaults to center if omitted.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/ellipse. Licence: CC BY-SA 2.5, code examples CC0.

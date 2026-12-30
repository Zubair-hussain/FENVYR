# `<easing-function>` CSS type: Syntax

```css
/* Keyword linear easing function */
linear                /* linear(0, 1) */

/* Custom linear easing functions */
linear(0, 0.25, 1)
linear(0, 0.25 75%, 1)

/* Keyword cubic Bézier easing functions */
ease                  /* cubic-bezier(0.25, 0.1, 0.25, 1) */
ease-in               /* cubic-bezier(0.42, 0, 1, 1) */
ease-out              /* cubic-bezier(0, 0, 0.58, 1) */
ease-in-out           /* cubic-bezier(0.42, 0, 0.58, 1) */

/* Custom cubic Bézier easing function */
cubic-bezier(0.25, 0.1, 0.25, 1)

/* Keyword step easing functions */
step-start            /* steps(1, jump-start) */
step-end              /* steps(1, jump-end) */

/* Custom step easing functions */
steps(4, end)
steps(10, jump-both)
```

### Values

An `<easing-function>` can be one of the following types:

- `<linear-easing-function>`
  - : Creates transitions that progress at a constant rate. This function can be specified using one of the following:
    - `linear`
      - : Specifies a constant rate of interpolation, with no change in the rate of progress throughout the duration (that is, no acceleration or deceleration).
        This keyword value is equivalent to `linear(0, 1)`.
        It can also be represented as `cubic-bezier(0, 0, 1, 1)`.

        ![Graph of Input progress to Output progress showing a line extending from the origin to (1, 1).](linear.svg)

        > [!NOTE]
        > The `linear` keyword is always interpreted as `linear(0, 1)`, whereas the function `linear(0, 1)` is interpreted as `linear(0 0%, 1 100%)`.

    - `linear()`
      - : Defines multiple points of progress using `&lt;number&gt;` values, with optional `&lt;percentage&gt;` values to control their timing.

- `<cubic-bezier-easing-function>`
  - : Creates smooth transitions with variable rates of change. This function can be specified using one of the following:
    - `ease`
      - : Represents the easing function `cubic-bezier(0.25, 0.1, 0.25, 1)`.
        It indicates that the interpolation starts slowly, accelerates sharply, and then slows gradually towards the end.
        It is similar to the `ease-in-out` keyword, though it accelerates more sharply at the beginning.

    - `ease-in`
      - : Represents the easing function `cubic-bezier(0.42, 0, 1, 1)`.
        It indicates that the interpolation starts slowly, then progressively speeds up until the end, at which point it stops abruptly.

    - `ease-out`
      - : Represents the easing function `cubic-bezier(0, 0, 0.58, 1)`.
        It indicates that the interpolation starts abruptly and then progressively slows down towards the end.

    - `ease-in-out`
      - : Represents the easing function `cubic-bezier(0.42, 0, 0.58, 1)`.
        It indicates that the interpolation starts slowly, speeds up, and then slows down towards the end.
        At the beginning, it behaves like the `ease-in` keyword; at the end, it is like the `ease-out` keyword.

        ![Graphs of Input progress to Output progress, of which ease shows a curved line quickly rising from the origin to (1, 1); ease-in shows a shallow curved line from the origin that straightens out as it approaches (1, 1); ease-out shows a straight diagonal line that slightly curves as it gets close to (1, 1); and ease-in-out shows a symmetrical, S-shaped line curving from the origin to (1, 1).](ease.svg)

    - `cubic-bezier()`
      - : Defines a custom curve using four `&lt;number&gt;` values that specify the coordinates of two control points.
        The x-coordinates must be in the range `[0, 1]`.

- `<step-easing-function>`
  - : Creates stepped transitions that divides the animation into a set number of equal-length intervals, causing the animation to jump from one step to the next rather than transitioning smoothly.
    This function can be specified using one of the following:
    - `step-start`
      - : Represents the easing function `steps(1, jump-start)` or `steps(1, start)`.
        It indicates that the interpolation jumps immediately to its final state, where it stays until the end.

    - `step-end`
      - : Represents the easing function `steps(1, jump-end)` or `steps(1, end)`.
        It indicates that the interpolation stays in its initial state until the end, at which point it jumps directly to its final state.

        ![Two graphs of Input progress to Output progress. In the step-start graph, an unfilled circle represents the origin point (0, 0), with a horizontal line extending from (0, 1) to (1, 1). In the step-end graph, a horizontal line extends from the origin to (1, 0), with an unfilled circle at (1,0) and a solid circle at (1, 1).](step.svg)

    - `steps()`
      - : Creates a stair-shaped curve using an `&lt;integer&gt;` to specify the number of intervals and an optional keyword to control the timing of jumps.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/easing-function. Licence: CC BY-SA 2.5, code examples CC0.

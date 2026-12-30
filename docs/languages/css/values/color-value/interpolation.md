# `<color>` CSS type: Interpolation

Color interpolation happens with [gradients](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/gradient), [transitions](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Transitions/Using), and [animations](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Animations/Using).

When interpolating `<color>` values, they are first converted to a given color space, and then each component of the [computed values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#computed_value) are interpolated linearly, with interpolation's speed being determined by the [easing function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/easing-function) in transitions and animations. The interpolation color space defaults to Oklab, but can be overridden through `&lt;color-interpolation-method&gt;` in some color-related functional notations.

### Interpolation with missing components

#### Interpolating colors in the same space

When interpolating colors that are exactly in the interpolation color space, missing components from one color are replaced with existing values of the same components from the other color.
For example, the following two expressions are equivalent:

```css
color-mix(in oklch, oklch(none 0.2 10), oklch(60% none 30))
color-mix(in oklch, oklch(60% 0.2 10), oklch(60% 0.2 30))
```

> [!NOTE]
> If a component is missing from both colors, this component will be missing after the interpolation.

#### Interpolating colors from different spaces: analogous components

If any color to be interpolated is not in the interpolation color space, its missing components are transferred into the converted color based on **analogous components** of the same category as described in the following table:

| Category     | Analogous components |
| ------------ | -------------------- |
| Reds         | `R`, `X`             |
| Greens       | `G`, `Y`             |
| Blues        | `B`, `Z`             |
| Lightness    | `L`                  |
| Colorfulness | `C`, `S`             |
| Hue          | `H`                  |
| a            | `a`                  |
| b            | `b`                  |

For example:

- `X` (`0.2`) in `color(xyz 0.2 0.1 0.6)` is analogous to `R` (`50%`) in `rgb(50% 70% 30%)`.
- `H` (`0deg`) in `hsl(0deg 100% 80%)` is analogous to `H` (`140`) in `oklch(80% 0.1 140)`.

Using OkLCh as the interpolation color space and the two colors below as an example:

```css
lch(80% 30 none)
color(display-p3 0.7 0.5 none)
```

The preprocessing procedure is:

1. Replace the missing components in both colors with a zero value:

   ```css
   lch(80% 30 0)
   color(display-p3 0.7 0.5 0)
   ```

2. Convert both colors into the interpolation color space:

   ```css
   oklch(83.915% 0.0902 0.28)
   oklch(63.612% 0.1522 78.748)
   ```

3. If any component of the converted colors is analogous to a missing component in the corresponding original color, reset it as a missing component:

   ```css
   oklch(83.915% 0.0902 none)
   oklch(63.612% 0.1522 78.748)
   ```

4. Replace any missing component with the same component from the other converted color:

   ```css
   oklch(83.915% 0.0902 78.748)
   oklch(63.612% 0.1522 78.748)
   ```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/color_value. Licence: CC BY-SA 2.5, code examples CC0.

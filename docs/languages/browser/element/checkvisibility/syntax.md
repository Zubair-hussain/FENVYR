# Element: checkVisibility() method: Syntax

```js
checkVisibility(options)
```

### Parameters

- `options` (optional)
  - : An object indicating additional checks to run.
    The possible options are:
    - `contentVisibilityAuto`
      - : `true` to check if the element `content-visibility` property has (or inherits) the value [`auto`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content-visibility#auto), and it is currently skipping its rendering.
        `false` by default.
    - `opacityProperty`
      - : `true` to check if the element `opacity` property has (or inherits) a value of `0`.
        `false` by default.
    - `visibilityProperty`
      - : `true` to check if the element is invisible due to the value of its `visibility` property.
        `false` by default.

        > [!NOTE]
        > Invisible elements include those that have [`visibility: hidden`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/visibility#hidden), and some element types that have [`visibility: collapse`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/visibility#collapse).

    - `checkOpacity`
      - : A historic alias for [`opacityProperty`](#opacityproperty).
    - `checkVisibilityCSS`
      - : A historic alias for [`visibilityProperty`](#visibilityproperty).

### Return value

`false` if any of the following conditions are met, otherwise `true`:

- The element doesn't have an associated box.
- The element `content-visibility` property has (or inherits) a value of [`hidden`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/visibility#hidden).
- `opacityProperty` (or `checkOpacity`) is `true` and the element `opacity` property has (or inherits) a value of `0`.
- `visibilityProperty` (or `checkVisibilityCSS`) is `true` and the element is invisible due to the value of its `visibility` property.
- `contentVisibilityAuto` is `true`, the `content-visibility` property has (or inherits) a value of [`auto`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content-visibility#auto), and element rendering is being skipped.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/checkVisibility. Licence: CC BY-SA 2.5, code examples CC0.

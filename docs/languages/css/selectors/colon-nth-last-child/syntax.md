# `:nth-last-child()` CSS pseudo-class: Syntax

```css
:nth-last-child(<nth> [of <complex-selector-list>]?) {
  /* ... */
}
```

### Parameters

The `:nth-last-child()` pseudo-class is specified with a single argument, which represents the pattern for matching elements, counting from the end.

#### Keyword values

- `odd`
  - : Represents elements whose numeric position in a series of siblings is odd: 1, 3, 5, etc., counting from the end.
- `even`
  - : Represents elements whose numeric position in a series of siblings is even: 2, 4, 6, etc., counting from the end.

#### Functional notation

- `<An+B>`
  - : Represents elements whose numeric position in a series of siblings matches the pattern `An+B`, for every positive integer or zero value of `n`, where:
    - `A` is an integer step size,
    - `B` is an integer offset,
    - `n` is all non-negative integers, starting from 0.

    It can be read as the `An+B`-th element of a list. The index of the first element, counting from the end, is `1`. The `A` and `B` must both have `&lt;integer&gt;` values.

#### The `of <selector>` syntax

By passing a selector argument, we can select the **nth-last** element that matches that selector. For example, the following selector matches the last three _important_ list items, which are assigned with `class="important"`.

```css
:nth-last-child(-n + 3 of li.important) {
}
```

> [!NOTE]
> This is different from moving the selector outside of the function, like:

```css
li.important:nth-last-child(-n + 3) {
}
```

This selector applies a style to list items if they are also within the last three children.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:nth-last-child. Licence: CC BY-SA 2.5, code examples CC0.

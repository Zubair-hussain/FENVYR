# `:nth-child()` CSS pseudo-class: Syntax

```css
:nth-child([ <An+B> | even | odd ] [of <complex-selector-list>]?) {
  /* ... */
}
```

### Parameters

`:nth-child()` takes a single argument that describes a pattern for matching element indices in a list of siblings. Element indices are 1-based.

#### Keyword values

- `odd`
  - : Represents elements whose numeric position in a series of siblings is odd: 1, 3, 5, etc.
- `even`
  - : Represents elements whose numeric position in a series of siblings is even: 2, 4, 6, etc.

#### Functional notation

- `<An+B>`
  - : Represents elements whose numeric position in a series of siblings matches the pattern `An+B`, for every positive integer or zero value of `n`, where:
    - `A` is an integer step size,
    - `B` is an integer offset,
    - `n` is all non-negative integers, starting from 0.

    It can be read as the `An+B`-th element of a list. The `A` and `B` must both have `&lt;integer&gt;` values.

#### The `of <selector>` syntax

By passing a selector argument, we can select the **nth** element that matches that selector. For example, the following selector matches the first three list items which have a `class="important"` set.

```css
:nth-child(-n + 3 of li.important) {
}
```

This is different from moving the selector outside of the function, like:

```css
li.important:nth-child(-n + 3) {
}
```

This selector selects list items if they are among the first three children and match the selector `li.important`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Selectors/:nth-child. Licence: CC BY-SA 2.5, code examples CC0.

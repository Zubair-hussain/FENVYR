# `@custom-media` CSS at-rule: Syntax

```css
@custom-media <extension-name> [<media-query-list> | true | false ];

@custom-media --media-query-name (width < 1200px);
@custom-media --media-query-name (width < 1200px), (orientation: portrait);
```

### Values

- `<extension-name>`
  - : A `dashed-ident`; the name identifying the custom media query.
- Represented value
  - : The value aliased by the custom media query. Possible values are:
    - `<media-query-list>`
      - : A comma-separated [list of `<media-query>` values](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#description).
    - `true`
      - : The `@custom-media` value always evaluates to `true`.
    - `false`
      - : The `@custom-media` value always evaluates to `false`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@custom-media. Licence: CC BY-SA 2.5, code examples CC0.

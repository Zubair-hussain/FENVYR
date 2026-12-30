# `@custom-media` CSS at-rule: Examples

### Updating multiple media queries

In this example, the `@custom-media` at-rule is used on a responsive website that uses a particular breakpoint in several places:

```css
@custom-media --narrow-window (width < 32em);

@media (--narrow-window) {
}

@media (--narrow-window) and (hover) {
}

@media (--narrow-window) and (orientation: portrait) {
}
```

If the breakpoint needs to be changed, it can be updated in one place to adjust all dependent media queries across the whole site.

### Grouping multiple responsive breakpoints

Here, the `@custom-media` at-rule is used to set multiple breakpoints in a single place, improving maintainability and simplifying responsive design management across multiple stylesheets:

```css
/* general.css */

@custom-media --mobile-screen (width < 480px);
@custom-media --tablet-screen (width < 768px);
@custom-media --laptop-screen (width < 1024px);
@custom-media --desktop-screen (width < 1440px);
@custom-media --widescreen (width > 1441px);
```

```css
/* layout.css */

.container {
  padding: 1rem;
}

@media (--mobile-screen) {
  .container {
    padding: 0.5rem;
  }
}

@media (--laptop-screen) {
  .container {
    max-width: 1200px;
  }
}

@media (--widescreen) {
  .container {
    max-width: 1400px;
    padding: 2rem;
  }
}
```

```css
/* typography.css */

@media (--tablet-screen) {
  .container {
    font-size: 0.9rem;
  }
}

@media (--laptop-screen) {
  .container {
    font-size: 1rem;
  }
}

@media (--widescreen) {
  .container {
    font-size: 1.1rem;
  }
}
```

Grouping all the breakpoints in a single location makes it easier to maintain the responsive design. When a breakpoint needs adjustment, it only requires a single update to the associated `@custom-media` definition, ensuring consistency across all stylesheets.

### Using `true` and `false` keywords

The following example shows how the `true` and `false` keywords can be used with `@custom-media` to create media queries that always or never match, respectively.

```css
@custom-media --enabled true;
@custom-media --disabled false;

@media (--enabled) {
  /* These styles always apply */
  body {
    background-color: blue;
  }
}

@media (--disabled) {
  /* These styles never apply */
  body {
    background-color: red;
  }
}
```

This can be useful for feature flags or conditional logic within stylesheets.

### Overriding existing `@custom-media` rules

In this example, one `@custom-media` rule is overridden by another `@custom-media` rule using the same `<dashed-ident>` name.

```css
@custom-media --mobile-breakpoint (width < 320px);

@media (--mobile-breakpoint) {
  .container {
    grid-template-columns: 2fr 1fr;
  }
}

@custom-media --mobile-breakpoint (width < 480px);
```

When multiple `@custom-media` rules use the same name, the rule that is in scope
at the time a `@media` rule is evaluated is used. Earlier references are not
retroactively updated when a later `@custom-media` rule is declared.

For example, in the code above, the `--mobile-breakpoint` reference inside the
`@media` rule is evaluated as `(width < 320px)`, so the `.container` rule is only
applied when the viewport is less than 320px wide, even though
`--mobile-breakpoint` is redefined as `(width < 480px)` later in the stylesheet.

> [!NOTE]
> The overriding behavior of `@custom-media` is still under discussion in the CSS
> specification and may change in the future. See the
> [Browser compatibility](#browser_compatibility) section for current support
> status.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@custom-media. Licence: CC BY-SA 2.5, code examples CC0.

# `!important` CSS keyword: Best practices

Avoid using `!important` to override specificity. When intentionally creating important declarations for UI requirements, comment in your CSS code to explain to maintainers why they should not override that feature.

Even when working to override high-specificity styles not under your control, such as styles in a third-party plugin declared with an [id selector](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/ID_selectors), you don't need to use `!important`. Consider instead importing the third-party stylesheet script into a [named or anonymous layer](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@layer) as your first cascade layer, instead of using `!important`. As long as the external styles do not include important declarations, your styles will take precedence over the widget styles, no matter the specificity.

If you need to override an external stylesheet containing important declarations, create a cascade layer containing the needed overrides, and declare that layer first.

### Accessibility concerns

Important styles from a user stylesheet take precedence over the author style sheet's important declarations, meaning adding an `!important` flag to a site's styles will not prevent individual users with special requirements, such as large fonts, from being able to override your styles by adding important styles in their own user's style sheet.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/important. Licence: CC BY-SA 2.5, code examples CC0.

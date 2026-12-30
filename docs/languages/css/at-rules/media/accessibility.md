# `@media` CSS at-rule: Accessibility

To best accommodate people who adjust a site's text size, use [`em`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types)s when you need a `&lt;length&gt;` for your [media queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Using).

Both [`em`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types) and [`px`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types) are valid units, but [`em`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types) works better if the user changes the browser text size.

Also consider media queries or [HTTP user agent client hints](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Client_hints#user_agent_client_hints) to improve the user's experience.
For example, the media query [`prefers-reduced-motion`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-reduced-motion) or the equivalent HTTP header `Sec-CH-Prefers-Reduced-Motion` can be used to minimize the amount of animation or motion used based on user preferences.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media. Licence: CC BY-SA 2.5, code examples CC0.

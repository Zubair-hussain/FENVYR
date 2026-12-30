# `rel="preload"` HTML attribute value

The `preload` value of the `<link>` element's [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link#rel) attribute lets you declare fetch requests in the
HTML's `<head>`, specifying resources that your page will need very soon, which you want to start loading early in the page lifecycle,
before browsers' main rendering machinery kicks in. This ensures they are available earlier and are less likely to block the page's render, improving performance. Even though the name contains the term _load_, it doesn't load and execute the script but only schedules it to be downloaded and cached with a higher priority.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Attributes/rel/preload. Licence: CC BY-SA 2.5, code examples CC0.

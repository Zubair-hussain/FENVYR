# <meta name="text-scale">

> This is experimental.

The **`text-scale`** value for the [`name`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name) attribute of a `<meta>` element enables opting the page in to having the `<html>` root element's initial `font-size` scale in proportion to OS and browser-level text scale settings.

> [!WARNING]
> If you include `<meta name="text-scale" content="scale" />` on your website to opt in to this text scaling behavior, you must test that it supports text sizes up to the maximum text-scaling factor for your target platforms. This typically ranges from 200% to over 300% on mobile platforms, with some accessibility features enabling even larger text scaling. Make sure your website does not look broken for users setting larger or smaller operating system font-size preferences.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/meta/name/text-scale. Licence: CC BY-SA 2.5, code examples CC0.

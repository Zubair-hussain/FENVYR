# `rel="preload"` HTML attribute value: CORS-enabled fetches

When preloading resources that are fetched with [CORS](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) enabled (e.g., [`fetch()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch), [`XMLHttpRequest`](https://developer.mozilla.org/en-US/docs/Web/API/XMLHttpRequest) or [fonts](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@font-face)), special care needs to be taken to setting the [`crossorigin`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link#crossorigin) attribute on your [`<link>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link) element. The attribute needs to be set to match the resource's CORS and credentials mode, even when the fetch is not cross-origin.

As mentioned above, one interesting case where this applies is font files. Because of various reasons, these have to be fetched using anonymous-mode CORS (see [Font fetching requirements](https://drafts.csswg.org/css-fonts/#font-fetching-requirements)).

Let's use this case as an example. You can see the full [example source code on GitHub](https://github.com/mdn/html-examples/tree/main/link-rel-preload/fonts) ([also see it live](https://mdn.github.io/html-examples/link-rel-preload/fonts/)):

```html
<head>
  <meta charset="utf-8" />
  <title>Web font example</title>

  <link
    rel="preload"
    href="fonts/cicle_fina-webfont.woff2"
    as="font"
    type="font/woff2"
    crossorigin />
  <link
    rel="preload"
    href="fonts/zantroke-webfont.woff2"
    as="font"
    type="font/woff2"
    crossorigin />

  <link href="style.css" rel="stylesheet" />
</head>
<body>
  …
</body>
```

Not only are we providing the MIME type hints in the `type` attributes, but we are also providing the `crossorigin` attribute to make sure the preload's CORS mode matches the eventual font resource request.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Attributes/rel/preload. Licence: CC BY-SA 2.5, code examples CC0.

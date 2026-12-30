# `rel="preload"` HTML attribute value: The basics

You most commonly use `<link>` to load a CSS file to style your page with:

```html
<link rel="stylesheet" href="styles/main.css" />
```

Here however, we will use a `rel` value of `preload`, which turns `<link>` into a preloader for any resource we want. You will also need to specify:

- The path to the resource in the [`href`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link#href) attribute.
- The type of resource in the [`as`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link#as) attribute.

An example might look like this (see our [JS and CSS example source](https://github.com/mdn/html-examples/tree/main/link-rel-preload/js-and-css), and [also live](https://mdn.github.io/html-examples/link-rel-preload/js-and-css/)):

```html
<head>
  <meta charset="utf-8" />
  <title>JS and CSS preload example</title>

  <link rel="preload" href="style.css" as="style" />
  <link rel="preload" href="main.js" as="script" />

  <link rel="stylesheet" href="style.css" />
</head>

<body>
  <h1>bouncing balls</h1>
  <canvas></canvas>

  <script src="main.js" defer></script>
</body>
```

Here we preload our CSS and JavaScript files so they will be available as soon as they are required for the rendering of the page later on. This example is trivial, as the browser probably discovers the `<link rel="stylesheet">` and `<script>` elements in the same chunk of HTML as the preloads, but the benefits can be seen much more clearly the later resources are discovered and the larger they are. For example:

- Resources that are pointed to from inside CSS, like fonts or images.
- Resources that JavaScript can request, like imported scripts.

`preload` has other advantages too. Using `as` to specify the type of content to be preloaded allows the browser to:

- Store in the cache for future requests, reusing the resource if appropriate.
- Apply the correct [content security policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) to the resource.
- Set the correct `Accept` request headers for it.

### What types of content can be preloaded?

Many content types can be preloaded. The possible `as` attribute values are:

- `fetch`: Resource to be accessed by a fetch or XHR request, such as an ArrayBuffer, WebAssembly binary, or JSON file.
- `font`: Font file.
- `image`: Image file.
- `script`: JavaScript file.
- `style`: CSS stylesheet.
- `track`: WebVTT file.

> [!NOTE]
> `font` and `fetch` preloading requires the `crossorigin` attribute to be set; see [CORS-enabled fetches](#cors-enabled_fetches) below.

> [!NOTE]
> There's more detail about these values and the web features they expect to be consumed by in the HTML spec — see [Link type "preload"](https://html.spec.whatwg.org/multipage/links.html#link-type-preload). Also note that the full list of values the `as` attribute can take is governed by the HTML spec — see [Link type "preload" destinations](https://html.spec.whatwg.org/multipage/links.html#preload-destination).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Attributes/rel/preload. Licence: CC BY-SA 2.5, code examples CC0.

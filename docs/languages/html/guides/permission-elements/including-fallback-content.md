# Permission elements: Including fallback content

You can include fallback content between a permission element's opening and closing tags that will be displayed if it isn't supported. For example, you might include a "Not supported" message within a `<geolocation>` element, or a regular `<button>` element that uses the [Geolocation API](https://developer.mozilla.org/en-US/docs/Web/API/Geolocation_API) to retrieve location data:

```html
<geolocation>
  <button id="fallback">Use location</button>
</geolocation>
```

In the case of an `<install>` element, you might include a message to point to instructions on how to install your site as an app on different browsers using their browser chrome features:

```html
<install>
  <p>
    Install this site as an app using your browser's install button
    (<a href="../install-instructions/">show me how</a>).
  </p>
</install>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Permission_elements. Licence: CC BY-SA 2.5, code examples CC0.

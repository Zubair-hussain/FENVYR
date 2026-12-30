# Import attributes: Examples

### Importing JSON modules with the type attribute

In `data.json`:

```json
{
  "name": "Shilpa"
}
```

In `index.html`:

```html
<!doctype html>
<html lang="en-US">
  <head>
    <meta charset="utf-8" />
    <script type="module">
      import data from "./data.json" with { type: "json" };

      const p = document.createElement("p");
      p.textContent = `name: ${data.name}`;
      document.body.appendChild(p);
    </script>
  </head>
  <body></body>
</html>
```

Start a local HTTP server (see [using modules on the web](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web)) and go to the `index.html` page. You should see `Shilpa` on the page.

> [!NOTE]
> JSON modules only have one default export. You cannot do named imports from them (like `import { name } from "data.json"`).

### Using import attributes with dynamic import

Import attributes are also accepted as the second parameter of the `import()` syntax.

```js
const data = await import("./data.json", {
  with: { type: "json" },
});
```

Note that, like static imports, dynamic imports are cached for the lifetime of the environment (e.g., a page or worker). If you expect this data to change (such as the latest news or a user's credits), use the [Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/with. Licence: CC BY-SA 2.5, code examples CC0.

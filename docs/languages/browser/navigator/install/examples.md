# Navigator: install() method: Examples

For complete demos, see:

- [Install the current app with `install()`](https://mdn.github.io/pwa-examples/install-demos/install-method-app/) ([source code](https://github.com/mdn/pwa-examples/tree/main/install-demos/install-method-app))
- [Install multiple apps from a catalog page with `install()`](https://mdn.github.io/pwa-examples/install-demos/install-method-catalog/) ([source code](https://github.com/mdn/pwa-examples/tree/main/install-demos/install-method-catalog))

### Install current document

To install the current document as a PWA, you can invoke the `install()` method on a user interaction event with no `options` object, provided the web manifest specifies an [`id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id) field. The browser will find the app's manifest via its [`<link rel="manifest">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/manifest) element.

```js
installBtn.addEventListener("click", () => {
  navigator.install();
});
```

### Install different documents

A third-party app catalog can provide one-click installation of any apps it wishes to, by specifying the app manifests in the `install()` function `manifest` properties:

```js
installBtn1.addEventListener("click", () => {
  navigator.install({
    manifest: "https://example1.com/app/manifest.json",
  });
});

installBtn2.addEventListener("click", () => {
  navigator.install({
    manifest: "https://example2.com/app/manifest.json",
  });
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/install. Licence: CC BY-SA 2.5, code examples CC0.

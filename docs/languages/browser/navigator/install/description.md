# Navigator: install() method: Description

The `install()` function provides a programmatic way for developers to create a `<button>` or other control that will install a [progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps) on the user's device. The app must meet the basic PWA [installability](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Making_PWAs_installable#installability) criteria.

This uses the same installation confirmation dialog as the browser's built-in install functionality, but it has some advantages. It allows the developer to create an install experience that is more consistent across supporting browsers, has greater flexibility as to where it can be implemented, and is easier to discover.

> [!NOTE]
> There is an equivalent HTML element, `<install>`, which provides a declarative mechanism to create such an install button.

> [!NOTE]
> Code running inside `<iframe>` elements is not permitted to use `Navigator.install()`.

### Usage contexts

There are three distinct usage contexts in which `install()` is useful:

1. **Same origin install: Install the current site**. If you just want to allow the user to install the current site they are looking at as a PWA, you can invoke the `install()` method on a user interaction event with no `options` object, and the browser will find the app's manifest via its [`<link rel="manifest">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/manifest) element.

   ```js
   installBtn.addEventListener("click", () => {
     navigator.install();
   });
   ```

2. **Same origin install: Install suite of apps from landing page**. If you have a site that contains multiple PWAs in separate sub-directories, you can provide multiple install buttons on the site's home page that invoke `install()` with different `manifest` options pointing to the manifests of the different apps to install.

   ```js
   installBtn1.addEventListener("click", () => {
     navigator.install({
       manifest: "https://example.com/app1/manifest.json",
     });
   });

   installBtn2.addEventListener("click", () => {
     navigator.install({
       manifest: "https://example.com/app2/manifest.json",
     });
   });

   installBtn3.addEventListener("click", () => {
     navigator.install({
       manifest: "https://example.com/app3/manifest.json",
     });
   });
   ```

3. **Cross origin install: Third party app store.** A third-party app catalog can provide one-click installation of any apps it wishes to, again by pointing to the app manifest:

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

You can specify absolute or relative URLs for `manifest` and `manifestId` values. If a relative URL is specified, it is resolved against the current document's base URL.

When the `install()` call includes a `manifest`, the permission flow is different — in addition to asking the user whether they want to install each specific app, they are also asked to confirm whether they give the current site permission to install apps. The permission feature behind this is `web-app-installation`, and it can be programmatically monitored using the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API).

### Including a `manifestId`

Installing an app requires a manifest ID, which represents the app's identity. Previous examples assume that the app manifests specify an [`id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id) field. This is best practice: see [Always include an `id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id#always_include_an_id). The browser can find the ID in the manifest, therefore `manifestId` properties are not required in your `install()` calls.

If your manifest doesn't include an `id` field, the browser will use the manifest's [`start_url`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/start_url) as the ID, but you must also include it in the `install()` method's `manifestId` property. If this does not match the ID of the app, installation will fail with a `DataError`.

For example:

```js
installBtn.addEventListener("click", () => {
  navigator.install({
    manifest: "https://example.com/app1/manifest.json",
    manifestId: "https://example1.com/app/index.html",
  });
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/install. Licence: CC BY-SA 2.5, code examples CC0.

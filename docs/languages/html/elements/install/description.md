# `<install>` HTML install element: Description

The `<install>` element provides a declarative browser-defined control that instructs the browser to install a [progressive web app (PWA)](https://developer.mozilla.org/en-US/docs/Glossary/Progressive_web_apps) on the user's device. It is a [permission element](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Permission_elements).

This uses the same installation confirmation dialog as the browser's built-in install functionality, but it has some advantages. It allows the developer to create an install experience that is more consistent across supporting browsers, has greater flexibility as to where it can be implemented, and is easier to discover.

> [!NOTE]
> There is an equivalent DOM method, `Navigator.install()`, which provides a programmatic mechanism to create such an install button.

The element's DOM API interface, `HTMLInstallElement`, provides features to access current validity status, manifest URL, and manifest ID. It also has events available to run code in response to changes in validity status and to report the result of the installation attempt.

See our [Permission elements](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Permission_elements) guide for more information on features that `<install>` shares with the other permission elements, such as setting the button language, including fallback content, validation and blocking mechanism, styling restrictions, and accessibility features.

### Usage contexts

There are three distinct usage contexts in which `<install>` is useful:

1. **Same origin install: Install the current site**. If you just want to allow the user to install the current site they are looking at as a PWA, you can provide an `<install>` element with no attributes, and the browser will find the app's manifest via its [`<link rel="manifest">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel/manifest) element.

   ```html
   <install></install>
   ```

2. **Same origin install: Install suite of apps from landing page**. If you have a site that contains multiple PWAs in separate sub-directories, you can provide multiple `<install>` elements on the site's home page with different `manifest` attributes pointing to the manifests of the different apps to install.

   ```html
   <p>
     Install app1:
     <install manifest="https://example.com/app1/manifest.json"></install>
   </p>
   <p>
     Install app2:
     <install manifest="https://example.com/app2/manifest.json"></install>
   </p>
   <p>
     Install app3:
     <install manifest="https://example.com/app3/manifest.json"></install>
   </p>
   ```

3. **Cross origin install: Third party app store.** A third-party app catalog can provide one-click installation of any apps it wishes to, again by pointing to the app manifest:

   ```html
   <p>
     Install app1:
     <install manifest="https://example1.com/app/manifest.json"></install>
   </p>
   <p>
     Install app2:
     <install manifest="https://example2.com/app/manifest.json"></install>
   </p>
   ```

### Including a `manifestId`

Installing an app requires a manifest ID, which represents the app's identity. In the examples we've already seen in this page, we've assumed that the app manifests specify an [`id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id) field. This is best practice: see [Always include an `id`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/id#always_include_an_id). The browser can find the ID in the manifest, therefore `manifestId` attributes are not required in your `<install>` elements.

If your manifest doesn't include an `id` field, the browser will use the manifest's [`start_url`](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/start_url) as the ID, but you must also include it in the `<install>` element's `manifestId` attribute. If this does not match the ID of the app, installation will fail (`InstallResultEvent.result` will equal `invalid-data`).

For example:

```html
<p>
  Install app1:
  <install
    manifest="https://example1.com/app/manifest.json"
    manifestId="https://example1.com/app/index.html">
  </install>
</p>
```

### Criteria for installing a PWA via `<install>`

For an app to be installed via an `<install>` element, the following criteria must be met:

- The app must meet the basic PWA [installability](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Making_PWAs_installable#installability) criteria, namely, it must have a valid manifest and must be served over HTTPS, or from a `localhost` address.
- The app must have a manifest ID available, either in the manifest file `id` field, or provided in the `<install>` element's `manifestId` attribute.
- The `<install>` element must be included in a top-level browsing context. It won't function when embedded in an `<iframe>`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/install. Licence: CC BY-SA 2.5, code examples CC0.

# Navigator: install() method: Security considerations

The `Navigator.install()` method is restricted to [secure contexts](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Secure_Contexts) (HTTPS), and requires that the user has recently interacted with the page ([transient user activation](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/User_activation) is required).

Access to the API is also controlled via the `web-app-installation` `Permissions-Policy` directive. Because code running inside `<iframe>` elements is not permitted to use `install()`, the only use for this policy directive is blocking your own document from using `install()` by setting the value to `()`.

In addition, when calling `Navigator.install()` with an options object, the user is asked to grant the current site permission to install apps. The current user permission status can be queried via the [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API) (the feature name is `web-app-installation`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/install. Licence: CC BY-SA 2.5, code examples CC0.

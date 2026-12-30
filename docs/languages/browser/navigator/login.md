# Navigator: login property

The **`login`** read-only property of the `Navigator` interface provides access to the browser's `NavigatorLogin` object, which a federated identity provider (IdP) can use to set its login status when a user signs into or out of the IdP.

See [Update login status using the Login Status API](https://developer.mozilla.org/en-US/docs/Web/API/FedCM_API/IDP_integration#update_login_status_using_the_login_status_api) for more details of how this is used.

## Value

A `NavigatorLogin` object.

## Examples

```js
/* Set logged-in status */
navigator.login.setStatus("logged-in");

/* Set logged-out status */
navigator.login.setStatus("logged-out");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/login. Licence: CC BY-SA 2.5, code examples CC0.

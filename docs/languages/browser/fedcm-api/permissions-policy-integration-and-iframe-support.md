# Federated Credential Management (FedCM) API: Permissions Policy integration and <iframe> support

The `identity-credentials-get` [Permissions-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) can be used to control permission to use FedCM.
More specifically, it permits usage of the following methods:

- `CredentialsContainer.get()`
- `IdentityCredential.disconnect()`
- `IdentityProvider.getUserInfo()`

Developers can explicitly grant permission for an `<iframe>` to use FedCM via the `allow` attribute:

```html
<iframe src="3rd-party.example" allow="identity-credentials-get"></iframe>
```

The availability of FedCM within `<iframe>`s enables a couple of use cases:

- Larger sites won't want a third-party sign-in script to gain control over the top-level frame; instead they will want to add that script and invoke FedCM from within an `<iframe>`.
- Some `<iframes>` may themselves require federated authentication.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FedCM_API. Licence: CC BY-SA 2.5, code examples CC0.

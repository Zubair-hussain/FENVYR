# Permissions API: Interfaces

- `Permissions`
  - : Provides the core Permission API functionality, such as methods for querying and revoking permissions.
- `PermissionStatus`
  - : Provides access to the current status of a permission, and an event handler to respond to changes in permission status.

### Extensions to other interfaces

- `Navigator.permissions` and `WorkerNavigator.permissions` (read-only)
  - : Provides access to the `Permissions` object from the main context and worker context respectively.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Permissions_API. Licence: CC BY-SA 2.5, code examples CC0.

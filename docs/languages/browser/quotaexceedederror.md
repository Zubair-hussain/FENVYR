# QuotaExceededError

The **`QuotaExceededError`** interface represents an error when a requested operation would exceed a system-imposed storage quota.

> [!NOTE]
> In browser versions before this interface was implemented, it was a regular `DOMException`. The subclassing allows for extra information like `quota` and `requested` to be included.

## Constructor

- `QuotaExceededError()`
  - : Creates a `QuotaExceededError` object.

## Instance properties

_Also inherits properties from its ancestor `DOMException`._

- `QuotaExceededError.quota` (read-only)
  - : Returns the system-defined storage limit (in bytes) that was exceeded.
- `requested` (read-only)
  - : Returns the amount of storage (in bytes) that was requested during the operation.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/QuotaExceededError. Licence: CC BY-SA 2.5, code examples CC0.

# WebOTP API: Interfaces

- `OTPCredential`
  - : Returned when a WebOTP `get()` call fulfills; includes a `code` property that contains the retrieved OTP.

### Extensions to other interfaces

- `CredentialsContainer.get()`, the `otp` option
  - : Calling `get()` with an `otp` option instructs the user agent to attempt to retrieve an OTP from the underlying system's SMS app.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebOTP_API. Licence: CC BY-SA 2.5, code examples CC0.

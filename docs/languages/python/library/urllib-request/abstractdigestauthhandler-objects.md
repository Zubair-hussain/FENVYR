# urllib.request --- Extensible library for opening URLs: AbstractDigestAuthHandler Objects

**`AbstractDigestAuthHandler.http_error_auth_reqed(authreq, host, req, headers)`**

   *authreq* should be the name of the header where the information about the realm
   is included in the request, *host* should be the host to authenticate to, *req*
   should be the (failed) `Request` object, and *headers* should be the
   error headers.

   *headers* must be a mapping-like object with case-insensitive lookup,
   such as `email.message.Message` or `wsgiref.headers.Headers`.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

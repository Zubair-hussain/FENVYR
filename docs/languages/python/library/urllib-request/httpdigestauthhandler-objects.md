# urllib.request --- Extensible library for opening URLs: HTTPDigestAuthHandler Objects

**`HTTPDigestAuthHandler.http_error_401(req, fp, code,  msg, hdrs)`**

   Retry the request with authentication information, if available.

   The `Request.data` is resent with the retried request. If it is a
   file-like object, it is first rewound to the position it was in before the
   original request was sent. If it cannot be rewound (it is not seekable) or
   is an iterator, the retry is abandoned and the `401` response is returned
   to the caller instead.

   Changed in version 3.16
      The request body is now resent when it is a file-like object. Previously
      an empty body was sent.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

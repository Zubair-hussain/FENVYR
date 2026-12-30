# http --- HTTP modules

**`http`**

**Source code:** `Lib/http/__init__.py`

--------------

`http` is a package that collects several modules for working with the
HyperText Transfer Protocol:

* `http.client` is a low-level HTTP protocol client; for high-level URL
  opening use `urllib.request`
* `http.server` contains basic HTTP server classes based on `socketserver`
* `http.cookies` has utilities for implementing state management with cookies
* `http.cookiejar` provides persistence of cookies

The `http` module also defines the following enums that help you work with http related code:

**`HTTPStatus`**

   New in version 3.5

   A subclass of `enum.IntEnum` that defines a set of HTTP status codes,
   reason phrases and long descriptions written in English.

   Usage:

```python
>>> from http import HTTPStatus
>>> HTTPStatus.OK
<HTTPStatus.OK: 200>
>>> HTTPStatus.OK == 200
True
>>> HTTPStatus.OK.value
200
>>> HTTPStatus.OK.phrase
'OK'
>>> HTTPStatus.OK.description
'Request fulfilled, document follows'
>>> list(HTTPStatus)
[<HTTPStatus.CONTINUE: 100>, <HTTPStatus.SWITCHING_PROTOCOLS: 101>, ...]
```

---
Source: Python documentation, https://docs.python.org/3/library/http.html. Licence: PSF License 2, examples 0BSD.

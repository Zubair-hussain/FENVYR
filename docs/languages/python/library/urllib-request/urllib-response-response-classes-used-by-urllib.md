# urllib.request --- Extensible library for opening URLs: urllib.response --- Response classes used by urllib

**`urllib.response`**

The `urllib.response` module defines functions and classes which define a
minimal file-like interface, including `read()` and `readline()`.
Functions defined by this module are used internally by the `urllib.request` module.
The typical response object is a `urllib.response.addinfourl` instance:

**`addinfourl`**

   **`url`**

      URL of the resource retrieved, commonly used to determine if a redirect was followed.

   **`headers`**

      Returns the headers of the response in the form of an
      `email.message.Message` instance.

   **`status`**

      New in version 3.9

      Status code returned by server.

   **`geturl()`**

      Deprecated since version 3.9
         Deprecated in favor of `addinfourl.url`.

   **`info()`**

      Deprecated since version 3.9
         Deprecated in favor of `addinfourl.headers`.

   **`code`**

      Deprecated since version 3.9
         Deprecated in favor of `addinfourl.status`.

   **`getcode()`**

      Deprecated since version 3.9
         Deprecated in favor of `addinfourl.status`.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

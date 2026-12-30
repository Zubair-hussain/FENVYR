# wsgiref --- WSGI Utilities and Reference Implementation: wsgiref.types -- WSGI types for static type checking

**`wsgiref.types`**

This module provides various types for static type checking as described
in `3333`.

New in version 3.11

**`StartResponse`**

   A `typing.Protocol` describing `start_response()`
   callables (`3333`).

**`WSGIEnvironment`**

   A type alias describing a WSGI environment dictionary.

**`WSGIApplication`**

   A type alias describing a WSGI application callable.

**`InputStream()`**

   A `typing.Protocol` describing a `WSGI Input Stream`.

**`ErrorStream()`**

   A `typing.Protocol` describing a `WSGI Error Stream`.

**`FileWrapper()`**

   A `typing.Protocol` describing a `file wrapper`.
   See `wsgiref.util.FileWrapper` for a concrete implementation of this
   protocol.

---
Source: Python documentation, https://docs.python.org/3/library/wsgiref.html. Licence: PSF License 2, examples 0BSD.

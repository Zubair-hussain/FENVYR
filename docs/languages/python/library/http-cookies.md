# http.cookies --- HTTP state management

**`http.cookies`**

**Source code:** `Lib/http/cookies.py`

--------------

The `http.cookies` module defines classes for abstracting the concept of
cookies, an HTTP state management mechanism. It supports both simple string-only
cookies, and provides an abstraction for having any serializable data-type as
cookie value.

The module formerly strictly applied the parsing rules described in the
`2109` and `2068` specifications.  It has since been discovered that
MSIE 3.0x didn't follow the character rules outlined in those specs; many
current-day browsers and servers have also relaxed parsing rules when it comes
to cookie handling.  As a result, this module now uses parsing rules that are a
bit less strict than they once were.

The character set, `string.ascii_letters`, `string.digits` and
`!#$%&'*+-.^_`|~:` denote the set of valid characters allowed by this module
in a cookie name (as `Morsel.key`).

Changed in version 3.3
   Allowed ':' as a valid cookie name character.

**Note:**

   On encountering an invalid cookie, `CookieError` is raised, so if your
   cookie data comes from a browser you should always prepare for invalid data
   and catch `CookieError` on parsing.

**`CookieError`**

   Exception failing because of `2109` invalidity: incorrect attributes,
   incorrect `Set-Cookie` header, etc.

**`BaseCookie([input])`**

   This class is a dictionary-like object whose keys are strings and whose values
   are `Morsel` instances. Note that upon setting a key to a value, the
   value is first converted to a `Morsel` containing the key and the value.

   If *input* is given, it is passed to the `load` method.

**`SimpleCookie([input])`**

   This class derives from `BaseCookie` and overrides `BaseCookie.value_decode`
   and `BaseCookie.value_encode`. `SimpleCookie` supports
   strings as cookie values. When setting the value, `SimpleCookie`
   calls the builtin `str` to convert
   the value to a string. Values received from HTTP are kept as strings.

**See also:**

   Module `http.cookiejar`
      HTTP cookie handling for web *clients*.  The `http.cookiejar` and
      `http.cookies` modules do not depend on each other.

   `2109` - HTTP State Management Mechanism
      This is the state management specification implemented by this module.

---
Source: Python documentation, https://docs.python.org/3/library/http.cookies.html. Licence: PSF License 2, examples 0BSD.

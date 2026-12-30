# http.cookiejar --- Cookie handling for HTTP clients: FileCookieJar subclasses and co-operation with web browsers

The following `CookieJar` subclasses are provided for reading and
writing.

**`MozillaCookieJar(filename=None, delayload=None, policy=None)`**

   A `FileCookieJar` that can load from and save cookies to disk in the
   Mozilla `cookies.txt` file format (which is also used by curl and the Lynx
   and Netscape browsers).

   **Note:**

      This loses information about `2965` cookies, and also about newer or
      non-standard cookie-attributes such as `port`.

   **Warning:**

      Back up your cookies before saving if you have cookies whose loss / corruption
      would be inconvenient (there are some subtleties which may lead to slight
      changes in the file over a load / save round-trip).

   Also note that cookies saved while Mozilla is running will get clobbered by
   Mozilla.

**`LWPCookieJar(filename=None, delayload=None, policy=None)`**

   A `FileCookieJar` that can load from and save cookies to disk in format
   compatible with the libwww-perl library's `Set-Cookie3` file format.  This is
   convenient if you want to store cookies in a human-readable file.

   Changed in version 3.8

      The filename parameter supports a `path-like object`.

---
Source: Python documentation, https://docs.python.org/3/library/http.cookiejar.html. Licence: PSF License 2, examples 0BSD.

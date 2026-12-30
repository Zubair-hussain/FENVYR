# http.cookiejar --- Cookie handling for HTTP clients

**`http.cookiejar`**

**Source code:** `Lib/http/cookiejar.py`

--------------

The `http.cookiejar` module defines classes for automatic handling of HTTP
cookies.  It is useful for accessing websites that require small pieces of data
-- `cookies` -- to be set on the client machine by an HTTP response from a
web server, and then returned to the server in later HTTP requests.

Both the regular Netscape cookie protocol and the protocol defined by
`2965` are handled.  RFC 2965 handling is switched off by default.
`2109` cookies are parsed as Netscape cookies and subsequently treated
either as Netscape or RFC 2965 cookies according to the 'policy' in effect.
Note that the great majority of cookies on the internet are Netscape cookies.
`http.cookiejar` attempts to follow the de-facto Netscape cookie protocol (which
differs substantially from that set out in the original Netscape specification),
including taking note of the `max-age` and `port` cookie-attributes
introduced with RFC 2965.

**Note:**

   The various named parameters found in `Set-Cookie` and
   `Set-Cookie2` headers (for example, `domain` and `expires`) are
   conventionally referred to as `attributes`.  To distinguish them from
   Python attributes, the documentation for this module uses the term
   `cookie-attribute` instead.

The module defines the following exception:

**`LoadError`**

   Instances of `FileCookieJar` raise this exception on failure to load
   cookies from a file.  `LoadError` is a subclass of `OSError`.

   Changed in version 3.3
      `LoadError` used to be a subtype of `IOError`, which is now an
      alias of `OSError`.

The following classes are provided:

**`CookieJar(policy=None)`**

   *policy* is an object implementing the `CookiePolicy` interface.

   The `CookieJar` class stores HTTP cookies.  It extracts cookies from HTTP
   requests, and returns them in HTTP responses. `CookieJar` instances
   automatically expire contained cookies when necessary.  Subclasses are also
   responsible for storing and retrieving cookies from a file or database.

**`FileCookieJar(filename=None, delayload=None, policy=None)`**

   *policy* is an object implementing the `CookiePolicy` interface.  For the
   other arguments, see the documentation for the corresponding attributes.

   A `CookieJar` which can load cookies from, and perhaps save cookies to, a
   file on disk.  Cookies are **NOT** loaded from the named file until either the
   `load` or `revert` method is called.  Subclasses of this class are
   documented in section `file-cookie-jar-classes`.

   This should not be initialized directly – use its subclasses below instead.

   Changed in version 3.8

      The filename parameter supports a `path-like object`.

**`CookiePolicy()`**

   This class is responsible for deciding whether each cookie should be accepted
   from / returned to the server.

**`DefaultCookiePolicy( blocked_domains=None, allowed_domains=None, netscape=True, rfc2965=False, rfc2109_as_netscape=None, hide_cookie2=False, strict_domain=False, strict_rfc2965_unverifiable=True, strict_ns_unverifiable=False, strict_ns_domain=DefaultCookiePolicy.DomainLiberal, strict_ns_set_initial_dollar=False, strict_ns_set_path=False, secure_protocols=("https", "wss") )`**

   Constructor arguments should be passed as keyword arguments only.
   *blocked_domains* is a sequence of domain names that we never accept cookies
   from, nor return cookies to. *allowed_domains* if not `None`, this is a
   sequence of the only domains for which we accept and return cookies.
   *secure_protocols* is a sequence of protocols for which secure cookies can be
   added to. By default *https* and *wss* (secure websocket) are considered
   secure protocols. For all other arguments, see the documentation for
   `CookiePolicy` and `DefaultCookiePolicy` objects.

   `DefaultCookiePolicy` implements the standard accept / reject rules for
   Netscape and `2965` cookies.  By default, `2109` cookies (that is, cookies
   received in a `Set-Cookie` header with a version cookie-attribute of
   1) are treated according to the RFC 2965 rules.  However, if RFC 2965 handling
   is turned off or `rfc2109_as_netscape` is `True`, RFC 2109 cookies are
   'downgraded' by the `CookieJar` instance to Netscape cookies, by
   setting the `Cookie.version` attribute of the `Cookie` instance to 0.
   `DefaultCookiePolicy` also provides some parameters to allow some
   fine-tuning of policy.

**`Cookie()`**

   This class represents Netscape, `2109` and `2965` cookies.  It is not
   expected that users of `http.cookiejar` construct their own `Cookie`
   instances.  Instead, if necessary, call `CookieJar.make_cookies` on a
   `CookieJar` instance.

**See also:**

   Module `urllib.request`
      URL opening with automatic cookie handling.

   Module `http.cookies`
      HTTP cookie classes, principally useful for server-side code.  The
      `http.cookiejar` and `http.cookies` modules do not depend on each
      other.

   https://curl.se/rfc/cookie_spec.html
      The specification of the original Netscape cookie protocol.  Though this is
      still the dominant protocol, the 'Netscape cookie protocol' implemented by all
      the major browsers (and `http.cookiejar`) only bears a passing resemblance to
      the one sketched out in `cookie_spec.html`.

   `2109` - HTTP State Management Mechanism
      Obsoleted by `2965`. Uses `Set-Cookie` with version=1.

   `2965` - HTTP State Management Mechanism
      The Netscape protocol with the bugs fixed.  Uses `Set-Cookie2` in
      place of `Set-Cookie`.  Not widely used.

   https://kristol.org/cookie/errata.html
      Unfinished errata to `2965`.

   `2964` - Use of HTTP State Management

---
Source: Python documentation, https://docs.python.org/3/library/http.cookiejar.html. Licence: PSF License 2, examples 0BSD.

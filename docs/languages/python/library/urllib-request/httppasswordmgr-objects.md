# urllib.request --- Extensible library for opening URLs: HTTPPasswordMgr Objects

These methods are available on `HTTPPasswordMgr` and
`HTTPPasswordMgrWithDefaultRealm` objects.

**`HTTPPasswordMgr.add_password(realm, uri, user, passwd)`**

   *uri* can be either a single URI, or a sequence of URIs. *realm*, *user* and
   *passwd* must be strings. The credentials for *realm* apply to any registered
   URI and to paths below it. If a URI includes a scheme,
   its credentials only match authentication URIs with the same scheme or no
   scheme. A URI without a scheme matches authentication URIs with any scheme.

   Changed in version 3.16
      Authentication credentials for URIs with a scheme are now scoped by
      that scheme.

**`HTTPPasswordMgr.find_user_password(realm, authuri)`**

   Get user/password for given realm and URI, if any.  This method will return
   `(None, None)` if there is no matching user/password.

   For `HTTPPasswordMgrWithDefaultRealm` objects, the realm `None` will be
   searched if the given *realm* has no matching user/password.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

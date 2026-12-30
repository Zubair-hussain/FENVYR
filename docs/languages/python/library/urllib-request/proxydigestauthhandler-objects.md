# urllib.request --- Extensible library for opening URLs: ProxyDigestAuthHandler Objects

**`ProxyDigestAuthHandler.http_error_407(req, fp, code,  msg, hdrs)`**

   Retry the request with authentication information, if available.

   For an `https` URL, the request goes through a tunnel that the proxy
   sets up in reply to a CONNECT request.  A 407 response can then come
   either from the proxy, rejecting the CONNECT, or from the origin server,
   through the tunnel.  Both are handled the same way: the request is retried
   with the credentials for the proxy, and those credentials are sent only in
   the CONNECT request, never to the origin server.  If the origin server
   keeps answering 407, `urllib.error.HTTPError` is raised.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

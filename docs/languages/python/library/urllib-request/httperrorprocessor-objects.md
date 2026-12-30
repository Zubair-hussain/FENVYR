# urllib.request --- Extensible library for opening URLs: HTTPErrorProcessor Objects

**`HTTPErrorProcessor.http_response(request, response)`**

   Process HTTP error responses.

   For 2xx status codes, the response object is returned immediately.

   For other status codes, this simply passes the job on to the
   `http_error_\` handler methods, via `OpenerDirector.error`.
   Eventually, `HTTPDefaultErrorHandler` will raise an
   `urllib.error.HTTPError` if no other handler handles the error.

**`HTTPErrorProcessor.https_response(request, response)`**

   Process HTTPS error responses.

   The behavior is same as `http_response`.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

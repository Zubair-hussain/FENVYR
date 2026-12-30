# Fetching internet resources with urllib: info and geturl

The response returned by urlopen (or the `urllib.error.HTTPError` instance) has two
useful methods `info` and `geturl` and is defined in the module
`urllib.response`.

* **geturl** - this returns the real URL of the page fetched. This is useful
  because `urlopen` (or the opener object used) may have followed a
  redirect. The URL of the page fetched may not be the same as the URL requested.

* **info** - this returns a dictionary-like object that describes the page
  fetched, particularly the headers sent by the server. It is currently an
  `http.client.HTTPMessage` instance.

Typical headers include 'Content-length', 'Content-type', and so on. See the
[Quick Reference to HTTP Headers](https://jkorpela.fi/http.html)
for a useful listing of HTTP headers with brief explanations of their meaning
and use.

---
Source: Python documentation, https://docs.python.org/3/howto/urllib2.html. Licence: PSF License 2, examples 0BSD.

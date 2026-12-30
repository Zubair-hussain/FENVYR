# urllib.request --- Extensible library for opening URLs: DataHandler Objects

**`DataHandler.data_open(req)`**

   Read a data URL. This kind of URL contains the content encoded in the URL
   itself. The data URL syntax is specified in `2397`. This implementation
   ignores white spaces in base64 encoded data URLs so the URL may be wrapped
   in whatever source file it comes from. But even though some browsers don't
   mind about a missing padding at the end of a base64 encoded data URL, this
   implementation will raise a `ValueError` in that case.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

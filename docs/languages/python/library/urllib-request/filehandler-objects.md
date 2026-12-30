# urllib.request --- Extensible library for opening URLs: FileHandler Objects

**`FileHandler.file_open(req)`**

   Open the file locally, if there is no host name, or the host name is
   `'localhost'`.

   Changed in version 3.2
      This method is applicable only for local hostnames.  When a remote
      hostname is given, a `urllib.error.URLError` is raised.

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.

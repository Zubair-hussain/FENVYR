# site --- Site-specific configuration hook: sitecustomize

**`sitecustomize`**

After these path manipulations, an attempt is made to import a module named
`sitecustomize`, which can perform arbitrary site-specific customizations.
It is typically created by a system administrator in the site-packages
directory.  If this import fails with an `ImportError` or its subclass
exception, and the exception's `ImportError.name`
attribute equals `'sitecustomize'`,
it is silently ignored.  If Python is started without output streams available, as
with `pythonw.exe` on Windows (which is used by default to start IDLE),
attempted output from `sitecustomize` is ignored.  Any other exception
causes a silent and perhaps mysterious failure of the process.

---
Source: Python documentation, https://docs.python.org/3/library/site.html. Licence: PSF License 2, examples 0BSD.

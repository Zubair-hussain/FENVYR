# site --- Site-specific configuration hook: usercustomize

**`usercustomize`**

After this, an attempt is made to import a module named `usercustomize`,
which can perform arbitrary user-specific customizations, if
`site.ENABLE_USER_SITE` is true.  This file is intended to be created in the
user site-packages directory (see below), which is part of `sys.path` unless
disabled by `-s`.  If this import fails with an `ImportError` or
its subclass exception, and the exception's `ImportError.name`
attribute equals `'usercustomize'`, it is silently ignored.

Note that for some non-Unix systems, `sys.prefix` and `sys.exec_prefix` are
empty, and the path manipulations are skipped; however the import of
`sitecustomize` and `usercustomize` is still attempted.

---
Source: Python documentation, https://docs.python.org/3/library/site.html. Licence: PSF License 2, examples 0BSD.

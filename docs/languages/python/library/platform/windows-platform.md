# platform ---  Access to underlying platform's identifying data: Windows platform

**`win32_ver(release='', version='', csd='', ptype='')`**

   Get additional version information from the Windows Registry and return a tuple
   `(release, version, csd, ptype)` referring to OS release, version number,
   CSD level (service pack) and OS type (multi/single processor). Values which
   cannot be determined are set to the defaults given as parameters (which all
   default to an empty string).

   As a hint: *ptype* is `'Uniprocessor Free'` on single processor NT machines
   and `'Multiprocessor Free'` on multi processor machines. The `'Free'` refers
   to the OS version being free of debugging code. It could also state `'Checked'`
   which means the OS version uses debugging code, i.e. code that checks arguments,
   ranges, etc.

**`win32_edition()`**

   Returns a string representing the current Windows edition, or `None` if the
   value cannot be determined.  Possible values include but are not limited to
   `'Enterprise'`, `'IoTUAP'`, `'ServerStandard'`, and `'nanoserver'`.

   New in version 3.8

**`win32_is_iot()`**

   Return `True` if the Windows edition returned by `win32_edition`
   is recognized as an IoT edition.

   New in version 3.8

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.

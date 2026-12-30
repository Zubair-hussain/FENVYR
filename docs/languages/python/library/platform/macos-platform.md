# platform ---  Access to underlying platform's identifying data: macOS platform

**`mac_ver(release='', versioninfo=('','',''), machine='')`**

   Get macOS version information and return it as tuple ``(release, versioninfo,
   machine)` with *versioninfo* being a tuple `(version, dev_stage,
   non_release_version)``.

   Entries which cannot be determined are set to `''`.  All tuple entries are
   strings.

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.

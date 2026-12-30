# platform ---  Access to underlying platform's identifying data: iOS platform

**`ios_ver(system='', release='', model='', is_simulator=False)`**

   Get iOS version information and return it as a
   `collections.namedtuple` with the following attributes:

   * `system` is the OS name; either `'iOS'` or `'iPadOS'`.
   * `release` is the iOS version number as a string (e.g., `'17.2'`).
   * `model` is the device model identifier; this will be a string like
     `'iPhone13,2'` for a physical device, or `'iPhone'` on a simulator.
   * `is_simulator` is a boolean describing if the app is running on a
     simulator or a physical device.

   Entries which cannot be determined are set to the defaults given as
   parameters.

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.

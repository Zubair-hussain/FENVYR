# zoneinfo --- IANA time zone support

**`zoneinfo`**

New in version 3.9

**Source code:** `Lib/zoneinfo`

--------------

The `zoneinfo` module provides a concrete time zone implementation to
support the IANA time zone database as originally specified in `615`. By
default, `zoneinfo` uses the system's time zone data if available; if no
system time zone data is available, the library will fall back to using the
first-party `tzdata` package available on PyPI.

**See also:**

    Module: `datetime`
        Provides the `datetime.time` and `datetime.datetime`
        types with which the `ZoneInfo` class is designed to be used.

    Package `tzdata`
        First-party package maintained by the CPython core developers to supply
        time zone data via PyPI.

---
Source: Python documentation, https://docs.python.org/3/library/zoneinfo.html. Licence: PSF License 2, examples 0BSD.

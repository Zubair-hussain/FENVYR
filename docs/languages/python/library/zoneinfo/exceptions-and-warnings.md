# zoneinfo --- IANA time zone support: Exceptions and warnings

**`ZoneInfoNotFoundError`**

    Raised when construction of a `ZoneInfo` object fails because the
    specified key could not be found on the system. This is a subclass of
    `KeyError`.

**`InvalidTZPathWarning`**

    Raised when `PYTHONTZPATH` contains an invalid component that will
    be filtered out, such as a relative path.

---
Source: Python documentation, https://docs.python.org/3/library/zoneinfo.html. Licence: PSF License 2, examples 0BSD.

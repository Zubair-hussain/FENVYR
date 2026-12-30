# zoneinfo --- IANA time zone support: Functions

**`available_timezones()`**

    Get a set containing all the valid keys for IANA time zones available
    anywhere on the time zone path. This is recalculated on every call to the
    function.

    This function only includes canonical zone names and does not include
    "special" zones such as those under the `posix/` and `right/`
    directories, the `posixrules`  or the `localtime` zone.

    **Caution:**

        This function may open a large number of files, as the best way to
        determine if a file on the time zone path is a valid time zone is to
        read the "magic string" at the beginning.

    **Note:**

        These values are not designed to be exposed to end-users; for user
        facing elements, applications should use something like CLDR (the
        Unicode Common Locale Data Repository) to get more user-friendly
        strings. See also the cautionary note on `ZoneInfo.key`.

**`reset_tzpath(to=None)`**

    Sets or resets the time zone search path (`TZPATH`) for the module.
    When called with no arguments, `TZPATH` is set to the default value.

    Calling `reset_tzpath` will not invalidate the `ZoneInfo` cache,
    and so calls to the primary `ZoneInfo` constructor will only use the new
    `TZPATH` in the case of a cache miss.

    The `to` parameter must be a `sequence` of strings or
    `os.PathLike` and not a string, all of which must be absolute paths.
    `ValueError` will be raised if something other than an absolute path
    is passed.

---
Source: Python documentation, https://docs.python.org/3/library/zoneinfo.html. Licence: PSF License 2, examples 0BSD.

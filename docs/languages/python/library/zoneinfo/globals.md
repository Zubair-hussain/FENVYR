# zoneinfo --- IANA time zone support: Globals

**`TZPATH`**

    A read-only sequence representing the time zone search path -- when
    constructing a `ZoneInfo` from a key, the key is joined to each entry in
    the `TZPATH`, and the first file found is used.

    `TZPATH` may contain only absolute paths, never relative paths,
    regardless of how it is configured.

    The object that `zoneinfo.TZPATH` points to may change in response to a
    call to `reset_tzpath`, so it is recommended to use
    `zoneinfo.TZPATH` rather than importing `TZPATH` from `zoneinfo` or
    assigning a long-lived variable to `zoneinfo.TZPATH`.

    For more information on configuring the time zone search path, see
    `zoneinfo_data_configuration`.

---
Source: Python documentation, https://docs.python.org/3/library/zoneinfo.html. Licence: PSF License 2, examples 0BSD.

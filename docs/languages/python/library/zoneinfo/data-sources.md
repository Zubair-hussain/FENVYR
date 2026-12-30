# zoneinfo --- IANA time zone support: Data sources

The `zoneinfo` module does not directly provide time zone data, and instead
pulls time zone information from the system time zone database or the
first-party PyPI package `tzdata`, if available. Some systems, including
notably Windows systems, do not have an IANA database available, and so for
projects targeting cross-platform compatibility that require time zone data, it
is recommended to declare a dependency on tzdata. If neither system data nor
tzdata are available, all calls to `ZoneInfo` will raise
`ZoneInfoNotFoundError`.

### Configuring the data sources

When `ZoneInfo(key)` is called, the constructor first searches the
directories specified in `TZPATH` for a file matching `key`, and on
failure looks for a match in the tzdata package. This behavior can be
configured in three ways:

1. The default `TZPATH` when not otherwise specified can be configured at
   `compile time`.
2. `TZPATH` can be configured using `an environment variable`.
3. At `runtime`, the search path can be
   manipulated using the `reset_tzpath` function.

#### Compile-time configuration

The default `TZPATH` includes several common deployment locations for the
time zone database (except on Windows, where there are no "well-known"
locations for time zone data). On POSIX systems, downstream distributors and
those building Python from source who know where their system
time zone data is deployed may change the default time zone path by specifying
the compile-time option `TZPATH` (or, more likely, the `configure
flag --with-tzpath`), which should be a string delimited by
`os.pathsep`.

On all platforms, the configured value is available as the `TZPATH` key in
`sysconfig.get_config_var`.

#### Environment configuration

When initializing `TZPATH` (either at import time or whenever
`reset_tzpath` is called with no arguments), the `zoneinfo` module will
use the environment variable `PYTHONTZPATH`, if it exists, to set the search
path.

**`PYTHONTZPATH`**

    This is an `os.pathsep`-separated string containing the time zone
    search path to use. It must consist of only absolute rather than relative
    paths. Relative components specified in `PYTHONTZPATH` will not be used,
    but otherwise the behavior when a relative path is specified is
    implementation-defined; CPython will raise `InvalidTZPathWarning`, but
    other implementations are free to silently ignore the erroneous component
    or raise an exception.

To set the system to ignore the system data and use the tzdata package
instead, set `PYTHONTZPATH=""`.

#### Runtime configuration

The TZ search path can also be configured at runtime using the
`reset_tzpath` function. This is generally not an advisable operation,
though it is reasonable to use it in test functions that require the use of a
specific time zone path (or require disabling access to the system time zones).

---
Source: Python documentation, https://docs.python.org/3/library/zoneinfo.html. Licence: PSF License 2, examples 0BSD.

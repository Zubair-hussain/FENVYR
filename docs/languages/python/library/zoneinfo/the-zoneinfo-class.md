# zoneinfo --- IANA time zone support: The ZoneInfo class

**`ZoneInfo(key)`**

    A concrete `datetime.tzinfo` subclass that represents an IANA time
    zone specified by the string `key`. Calls to the primary constructor will
    always return objects that compare identically; put another way, barring
    cache invalidation via `ZoneInfo.clear_cache`, for all values of
    `key`, the following assertion will always be true:

```python
a = ZoneInfo(key)
b = ZoneInfo(key)
assert a is b
```

    `key` must be in the form of a relative, normalized POSIX path, with no
    up-level references. The constructor will raise `ValueError` if a
    non-conforming key is passed.

    If no file matching `key` is found, the constructor will raise
    `ZoneInfoNotFoundError`.

The `ZoneInfo` class has two alternate constructors:

**`ZoneInfo.from_file(file_obj, /, key=None)`**

    Constructs a `ZoneInfo` object from a file-like object returning bytes
    (e.g. a file opened in binary mode or an `io.BytesIO` object).
    Unlike the primary constructor, this always constructs a new object.

    The `key` parameter sets the name of the zone for the purposes of
    `object.__str__` and `object.__repr__`.

    Objects created via this constructor cannot be pickled (see pickling).

    `ValueError` is raised if the data read from *file_obj* is not a valid
    TZif file.

**`ZoneInfo.no_cache(key)`**

    An alternate constructor that bypasses the constructor's cache. It is
    identical to the primary constructor, but returns a new object on each
    call. This is most likely to be useful for testing or demonstration
    purposes, but it can also be used to create a system with a different cache
    invalidation strategy.

    Objects created via this constructor will also bypass the cache of a
    deserializing process when unpickled.

    **Caution:**

        Using this constructor may change the semantics of your datetimes in
        surprising ways, only use it if you know that you need to.

The following class methods are also available:

**`ZoneInfo.clear_cache(*, only_keys=None)`**

    A method for invalidating the cache on the `ZoneInfo` class. If no
    arguments are passed, all caches are invalidated and the next call to
    the primary constructor for each key will return a new instance.

    If an iterable of key names is passed to the `only_keys` parameter, only
    the specified keys will be removed from the cache. Keys passed to
    `only_keys` but not found in the cache are ignored.

    **Warning:**

        Invoking this function may change the semantics of datetimes using
        `ZoneInfo` in surprising ways; this modifies module state
        and thus may have wide-ranging effects. Only use it if you know that you
        need to.

The class has one attribute:

**`ZoneInfo.key`**

    This is a read-only `attribute` that returns the value of `key`
    passed to the constructor, which should be a lookup key in the IANA time
    zone database (e.g. `America/New_York`, `Europe/Paris` or
    `Asia/Tokyo`).

    For zones constructed from file without specifying a `key` parameter,
    this will be set to `None`.

    **Note:**

        Although it is a somewhat common practice to expose these to end users,
        these values are designed to be primary keys for representing the
        relevant zones and not necessarily user-facing elements.  Projects like
        CLDR (the Unicode Common Locale Data Repository) can be used to get
        more user-friendly strings from these keys.

### String representations

The string representation returned when calling `str` on a
`ZoneInfo` object defaults to using the `ZoneInfo.key` attribute (see
the note on usage in the attribute documentation):

```python
>>> zone = ZoneInfo("Pacific/Kwajalein")
>>> str(zone)
'Pacific/Kwajalein'

>>> when = dt.datetime(2020, 4, 1, 3, 15, tzinfo=zone)
>>> f"{when.isoformat()} [{when.tzinfo}]"
'2020-04-01T03:15:00+12:00 [Pacific/Kwajalein]'
```

For objects constructed from a file without specifying a `key` parameter,
`str` falls back to calling `repr`. `ZoneInfo`'s `repr` is
implementation-defined and not necessarily stable between versions, but it is
guaranteed not to be a valid `ZoneInfo` key.

### Pickle serialization

Rather than serializing all transition data, `ZoneInfo` objects are
serialized by key, and `ZoneInfo` objects constructed from files (even those
with a value for `key` specified) cannot be pickled.

The behavior of a `ZoneInfo` file depends on how it was constructed:

1. `ZoneInfo(key)`: When constructed with the primary constructor, a
   `ZoneInfo` object is serialized by key, and when deserialized, the
   deserializing process uses the primary and thus it is expected that these
   are the same object as other references to the same time
   zone.  For example, if `europe_berlin_pkl` is a string containing a pickle
   constructed from `ZoneInfo("Europe/Berlin")`, one would expect the
   following behavior:

```python
>>> a = ZoneInfo("Europe/Berlin")
>>> b = pickle.loads(europe_berlin_pkl)
>>> a is b
True
```

2. `ZoneInfo.no_cache(key)`: When constructed from the cache-bypassing
   constructor, the `ZoneInfo` object is also serialized by key, but when
   deserialized, the deserializing process uses the cache bypassing
   constructor. If `europe_berlin_pkl_nc` is a string containing a pickle
   constructed from `ZoneInfo.no_cache("Europe/Berlin")`, one would expect
   the following behavior:

```python
>>> a = ZoneInfo("Europe/Berlin")
>>> b = pickle.loads(europe_berlin_pkl_nc)
>>> a is b
False
```

3. `ZoneInfo.from_file(file_obj, /, key=None)`: When constructed from a file, the
   `ZoneInfo` object raises an exception on pickling. If an end user wants to
   pickle a `ZoneInfo` constructed from a file, it is recommended that they
   use a wrapper type or a custom serialization function: either serializing by
   key or storing the contents of the file object and serializing that.

This method of serialization requires that the time zone data for the required
key be available on both the serializing and deserializing side, similar to the
way that references to classes and functions are expected to exist in both the
serializing and deserializing environments. It also means that no guarantees
are made about the consistency of results when unpickling a `ZoneInfo`
pickled in an environment with a different version of the time zone data.

---
Source: Python documentation, https://docs.python.org/3/library/zoneinfo.html. Licence: PSF License 2, examples 0BSD.

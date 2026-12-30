# datetime --- Basic date and time types: time objects

A `.time` object represents a (local) time of day, independent of any particular
day, and subject to adjustment via a `tzinfo` object.

**`time(hour=0, minute=0, second=0, microsecond=0, tzinfo=None, *, fold=0)`**

   All arguments are optional. *tzinfo* may be `None`, or an instance of a
   `tzinfo` subclass. The remaining arguments must be integers in the
   following ranges:

   * `0 <= hour < 24`,
   * `0 <= minute < 60`,
   * `0 <= second < 60`,
   * `0 <= microsecond < 1000000`,
   * `fold in [0, 1]`.

   If an argument outside those ranges is given, `ValueError` is raised. All
   default to 0 except *tzinfo*, which defaults to `None`.

Class attributes:

**`time.min`**

   The earliest representable `.time`, `time(0, 0, 0, 0)`.

**`time.max`**

   The latest representable `.time`, `time(23, 59, 59, 999999)`.

**`time.resolution`**

   The smallest possible difference between non-equal `.time` objects,
   `timedelta(microseconds=1)`, although note that arithmetic on
   `.time` objects is not supported.

Instance attributes (read-only):

**`time.hour`**

   In `range(24)`.

**`time.minute`**

   In `range(60)`.

**`time.second`**

   In `range(60)`.

**`time.microsecond`**

   In `range(1000000)`.

**`time.tzinfo`**

   The object passed as the tzinfo argument to the `.time` constructor, or
   `None` if none was passed.

**`time.fold`**

   In `[0, 1]`. Used to disambiguate wall times during a repeated interval. (A
   repeated interval occurs when clocks are rolled back at the end of daylight saving
   time or when the UTC offset for the current zone is decreased for political reasons.)
   The values 0 and 1 represent, respectively, the earlier and later of the two
   moments with the same wall time representation.

   New in version 3.6

`.time` objects support equality and order comparisons,
where `a` is considered less than `b` when `a` precedes `b` in time.

Naive and aware `time` objects are never equal.
Order comparison between naive and aware `time` objects raises
`TypeError`.

If both comparands are aware, and have the same `.time.tzinfo`
attribute, the `tzinfo` and `fold` attributes are
ignored and the base times are compared. If both comparands are aware and
have different `tzinfo` attributes, the comparands are first adjusted by
subtracting their UTC offsets (obtained from `self.utcoffset()`).

Changed in version 3.3
  Equality comparisons between aware and naive `.time` instances
  don't raise `TypeError`.

In Boolean contexts, a `.time` object is always considered to be true.

Changed in version 3.5
   Before Python 3.5, a `.time` object was considered to be false if it
   represented midnight in UTC. This behavior was considered obscure and
   error-prone and has been removed in Python 3.5. See `13936` for more
   information.

Other constructors:

**`time.fromisoformat(time_string)`**

   Return a `.time` corresponding to a *time_string* in any valid
   ISO 8601 format, with the following exceptions:

   1. Time zone offsets may have fractional seconds.
   2. The leading `T`, normally required in cases where there may be ambiguity between
      a date and a time, is not required.
   3. Fractional seconds may have any number of digits (anything beyond 6 will
      be truncated).
   4. Fractional hours and minutes are not supported.

   Examples:

```python
>>> import datetime as dt
>>> dt.time.fromisoformat('04:23:01')
datetime.time(4, 23, 1)
>>> dt.time.fromisoformat('T04:23:01')
datetime.time(4, 23, 1)
>>> dt.time.fromisoformat('T042301')
datetime.time(4, 23, 1)
>>> dt.time.fromisoformat('04:23:01.000384')
datetime.time(4, 23, 1, 384)
>>> dt.time.fromisoformat('04:23:01,000384')
datetime.time(4, 23, 1, 384)
>>> dt.time.fromisoformat('04:23:01+04:00')
datetime.time(4, 23, 1, tzinfo=datetime.timezone(datetime.timedelta(seconds=14400)))
>>> dt.time.fromisoformat('04:23:01Z')
datetime.time(4, 23, 1, tzinfo=datetime.timezone.utc)
>>> dt.time.fromisoformat('04:23:01+00:00')
datetime.time(4, 23, 1, tzinfo=datetime.timezone.utc)
```

   New in version 3.7
   Changed in version 3.11
      Previously, this method only supported formats that could be emitted by
      `time.isoformat`.

**`time.strptime(date_string, format)`**

   Return a `.time` corresponding to *date_string*, parsed according to
   *format*.

   If *format* does not contain microseconds or timezone information, this is equivalent to:

```python
time(*(time.strptime(date_string, format)[3:6]))
```

   `ValueError` is raised if the *date_string* and *format*
   cannot be parsed by `time.strptime` or if it returns a value which is not a
   time tuple.  See also `strftime-strptime-behavior` and
   `time.fromisoformat`.

   New in version 3.14

Instance methods:

**`time.replace(hour=self.hour, minute=self.minute, second=self.second, \`**

   microsecond=self.microsecond, tzinfo=self.tzinfo, *, fold=0)

   Return a new `.time` with the same values, but with specified
   parameters updated. Note that `tzinfo=None` can be specified to create a
   naive `time` from an aware `time`, without conversion of the
   time data.

   `.time` objects are also supported by generic function
   `copy.replace`.

   Changed in version 3.6
      Added the *fold* parameter.

**`time.isoformat(timespec='auto')`**

   Return a string representing the time in ISO 8601 format, one of:

   - `HH:MM:SS.ffffff`, if `microsecond` is not 0
   - `HH:MM:SS`, if `microsecond` is 0
   - `HH:MM:SS.ffffff+HH:MM[:SS[.ffffff]]`, if `utcoffset` does not return `None`
   - `HH:MM:SS+HH:MM[:SS[.ffffff]]`, if `microsecond` is 0 and `utcoffset` does not return `None`

   The optional argument *timespec* specifies the number of additional
   components of the time to include (the default is `'auto'`).
   It can be one of the following:

   - `'auto'`: Same as `'seconds'` if `microsecond` is 0,
     same as `'microseconds'` otherwise.
   - `'hours'`: Include the `hour` in the two-digit `HH` format.
   - `'minutes'`: Include `hour` and `minute` in `HH:MM` format.
   - `'seconds'`: Include `hour`, `minute`, and `second`
     in `HH:MM:SS` format.
   - `'milliseconds'`: Include full time, but truncate fractional second
     part to milliseconds. `HH:MM:SS.sss` format.
   - `'microseconds'`: Include full time in `HH:MM:SS.ffffff` format.

   **Note:**

      Excluded time components are truncated, not rounded.

   `ValueError` will be raised on an invalid *timespec* argument.

   Example:

```python
>>> import datetime as dt
>>> dt.time(hour=12, minute=34, second=56, microsecond=123456).isoformat(timespec='minutes')
'12:34'
>>> my_time = dt.time(hour=12, minute=34, second=56, microsecond=0)
>>> my_time.isoformat(timespec='microseconds')
'12:34:56.000000'
>>> my_time.isoformat(timespec='auto')
'12:34:56'
```

   Changed in version 3.6
      Added the *timespec* parameter.

**`time.__str__()`**

   For a time `t`, `str(t)` is equivalent to `t.isoformat()`.

**`time.strftime(format)`**

   Return a string representing the time, controlled by an explicit format
   string.  See also `strftime-strptime-behavior` and `time.isoformat`.

**`time.__format__(format)`**

   Same as `.time.strftime`. This makes it possible to specify
   a format string for a `.time` object in `formatted string
   literals` and when using `str.format`.
   See also `strftime-strptime-behavior` and `time.isoformat`.

**`time.utcoffset()`**

   If `.tzinfo` is `None`, returns `None`, else returns
   `self.tzinfo.utcoffset(None)`, and raises an exception if the latter doesn't
   return `None` or a `timedelta` object with magnitude less than one day.

   Changed in version 3.7
      The UTC offset is not restricted to a whole number of minutes.

**`time.dst()`**

   If `.tzinfo` is `None`, returns `None`, else returns
   `self.tzinfo.dst(None)`, and raises an exception if the latter doesn't return
   `None`, or a `timedelta` object with magnitude less than one day.

   Changed in version 3.7
      The DST offset is not restricted to a whole number of minutes.

**`time.tzname()`**

   If `.tzinfo` is `None`, returns `None`, else returns
   `self.tzinfo.tzname(None)`, or raises an exception if the latter doesn't
   return `None` or a string object.

### Examples of usage: `time`

Examples of working with a `.time` object:

```python
>>> import datetime as dt
>>> class TZ1(dt.tzinfo):
...     def utcoffset(self, when):
...         return dt.timedelta(hours=1)
...     def dst(self, when):
...         return dt.timedelta(0)
...     def tzname(self, when):
...         return "+01:00"
...     def  __repr__(self):
...         return f"{self.__class__.__name__}()"
...
>>> t = dt.time(12, 10, 30, tzinfo=TZ1())
>>> t
datetime.time(12, 10, 30, tzinfo=TZ1())
>>> t.isoformat()
'12:10:30+01:00'
>>> t.dst()
datetime.timedelta(0)
>>> t.tzname()
'+01:00'
>>> t.strftime("%H:%M:%S %Z")
'12:10:30 +01:00'
>>> 'The {} is {:%H:%M}.'.format("time", t)
'The time is 12:10.'
```

---
Source: Python documentation, https://docs.python.org/3/library/datetime.html. Licence: PSF License 2, examples 0BSD.

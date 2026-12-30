# datetime --- Basic date and time types: Available types

**`date`**

   An idealized naive date, assuming the current Gregorian calendar always was, and
   always will be, in effect. Attributes: `year`, `month`, and
   `day`.

**`time`**

   An idealized time, independent of any particular day, assuming that every day
   has exactly 24\*60\*60 seconds.  (There is no notion of "leap seconds" here.)
   Attributes: `hour`, `minute`, `second`, `microsecond`,
   and `.tzinfo`.

**`datetime`**

   A combination of a date and a time. Attributes: `year`, `month`,
   `day`, `hour`, `minute`, `second`, `microsecond`,
   and `.tzinfo`.

**`timedelta`**

   A duration expressing the difference between two `.datetime`
   or `date` instances to microsecond resolution.

**`tzinfo`**

   An abstract base class for time zone information objects. These are used by the
   `.datetime` and `.time` classes to provide a customizable notion of
   time adjustment (for example, to account for time zone and/or daylight saving
   time).

**`timezone`**

   A class that implements the `tzinfo` abstract base class as a
   fixed offset from the UTC.

   New in version 3.2

Objects of these types are immutable.

Subclass relationships:

### Common properties

The `date`, `.datetime`, `.time`, and `timezone` types
share these common features:

- Objects of these types are immutable.
- Objects of these types are `hashable`, meaning that they can be used as
  dictionary keys.
- Objects of these types support efficient pickling via the `pickle` module.

### Determining if an object is aware or naive

Objects of the `date` type are always naive.

An object of type `.time` or `.datetime` may be aware or naive.

A `.datetime` object `d` is aware if
`d.utcoffset()` does not return `None`.
Otherwise, `d` is naive.

A `.time` object `t` is aware if
`t.utcoffset()` does not return `None`.
Otherwise, `t` is naive.

The distinction between aware and naive doesn't apply to `timedelta`
objects.

---
Source: Python documentation, https://docs.python.org/3/library/datetime.html. Licence: PSF License 2, examples 0BSD.

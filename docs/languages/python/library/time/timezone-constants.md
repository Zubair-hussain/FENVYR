# time --- Time access and conversions: Timezone Constants

**`altzone`**

   The offset of the local DST timezone, in seconds west of UTC, if one is defined.
   This is negative if the local DST timezone is east of UTC (as in Western Europe,
   including the UK).  Only use this if `daylight` is nonzero.  See note below.

**`daylight`**

   Nonzero if a DST timezone is defined.  See note below.

**`timezone`**

   The offset of the local (non-DST) timezone, in seconds west of UTC (negative in
   most of Western Europe, positive in the US, zero in the UK).  See note below.

**`tzname`**

   A tuple of two strings: the first is the name of the local non-DST timezone, the
   second is the name of the local DST timezone.  If no DST timezone is defined,
   the second string should not be used.  See note below.

**Note:**

   For the above Timezone constants (`altzone`, `daylight`, `timezone`,
   and `tzname`), the value is determined by the timezone rules in effect
   at module load time or the last time `tzset` is called and may be incorrect
   for times in the past.  It is recommended to use the `struct_time.tm_gmtoff` and
   `struct_time.tm_zone` results from `localtime` to obtain timezone information.

**See also:**

   Module `datetime`
      More object-oriented interface to dates and times.

   Module `locale`
      Internationalization services.  The locale setting affects the interpretation
      of many format specifiers in `strftime` and `strptime`.

   Module `calendar`
      General calendar-related functions.   `calendar.timegm` is the
      inverse of `gmtime` from this module.

---
Source: Python documentation, https://docs.python.org/3/library/time.html. Licence: PSF License 2, examples 0BSD.

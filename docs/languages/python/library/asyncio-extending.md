# Extending

asyncio can be extended by writing custom event loops, and by writing
custom future and task implementations which work with the event loops
of asyncio. This page describes the helpers which asyncio provides for
these purposes.

**Important:**

   It is important to understand that the APIs described on this page
   are *internal* APIs of asyncio. They are documented only for the
   authors of third-party event loops and task implementations, and they
   should not be used by application code.

   Since these APIs are internal, they are not covered by the backwards
   compatibility policy (`387`) and can change or be removed in a
   new Python version without a deprecation period. Third-party code
   which relies on them should be tested against every new Python
   version.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-extending.html. Licence: PSF License 2, examples 0BSD.

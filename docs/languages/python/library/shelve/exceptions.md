# shelve --- Python object persistence: Exceptions

**`ShelveError`**

   Exception raised when one of the arguments *deserializer* and *serializer*
   is missing in the `shelve.open`, `Shelf`, `BsdDbShelf`
   and `DbfilenameShelf`.

   The *deserializer* and *serializer* arguments must be given together.

   New in version 3.15

**See also:**

   Module `dbm`
      Generic interface to `dbm`-style databases.

   Module `pickle`
      Object serialization used by `shelve`.

---
Source: Python documentation, https://docs.python.org/3/library/shelve.html. Licence: PSF License 2, examples 0BSD.

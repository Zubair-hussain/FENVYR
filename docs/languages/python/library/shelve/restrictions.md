# shelve --- Python object persistence: Restrictions

* The choice of which database package will be used (such as `dbm.ndbm` or
  `dbm.gnu`) depends on which interface is available.  Therefore it is not
  safe to open the database directly using `dbm`.  The database is also
  (unfortunately) subject to the limitations of `dbm`, if it is used ---
  this means that (the pickled representation of) the objects stored in the
  database should be fairly small, and in rare cases key collisions may cause
  the database to refuse updates.

* The `shelve` module does not support *concurrent* read/write access to
  shelved objects.  (Multiple simultaneous read accesses are safe.)  When a
  program has a shelf open for writing, no other program should have it open for
  reading or writing.  Unix file locking can be used to solve this, but this
  differs across Unix versions and requires knowledge about the database
  implementation used.

* On macOS `dbm.ndbm` can silently corrupt the database file on updates,
  which can cause hard crashes when trying to read from the database.

* `Shelf.reorganize` may not be available for all database packages and
  may temporarily increase resource usage (especially disk space) when called.
  Additionally, it will never run automatically and instead needs to be called
  explicitly.

**`Shelf(dict, protocol=None, writeback=False, \`**

                 keyencoding='utf-8', *, serializer=None, deserializer=None)

   A subclass of `collections.abc.MutableMapping` which stores pickled
   values in the *dict* object.

   By default, pickles created with `pickle.DEFAULT_PROTOCOL` are used
   to serialize values.  The version of the pickle protocol can be specified
   with the *protocol* parameter.  See the `pickle` documentation for a
   discussion of the pickle protocols.

   If the *writeback* parameter is `True`, the object will hold a cache of all
   entries accessed and write them back to the *dict* at sync and close times.
   This allows natural operations on mutable entries, but can consume much more
   memory and make sync and close take a long time.

   The *keyencoding* parameter is the encoding used to encode keys before they
   are used with the underlying dict.

   The *serializer* and *deserializer* parameters have the same interpretation
   as in `shelve.open`.

   A `Shelf` object can also be used as a context manager, in which
   case it will be automatically closed when the `with` block ends.

   Changed in version 3.2
      Added the *keyencoding* parameter; previously, keys were always encoded in
      UTF-8.

   Changed in version 3.4
      Added context manager support.

   Changed in version 3.10
      `pickle.DEFAULT_PROTOCOL` is now used as the default pickle
      protocol.

   Changed in version 3.15
      Added the *serializer* and *deserializer* parameters.

**`BsdDbShelf(dict, protocol=None, writeback=False, \`**

                      keyencoding='utf-8', *, \
                      serializer=None, deserializer=None)

   A subclass of `Shelf` which exposes `first`, `next`,
   `previous`, `last` and `set_location` methods.
   These are available
   in the third-party `bsddb` module from [pybsddb](https://www.jcea.es/programacion/pybsddb.htm) but not in other database
   modules.  The *dict* object passed to the constructor must support those
   methods.  This is generally accomplished by calling one of
   `bsddb.hashopen`, `bsddb.btopen` or `bsddb.rnopen`.  The
   optional *protocol*, *writeback*, *keyencoding*, *serializer* and *deserializer*
   parameters have the same interpretation as in `shelve.open`.

   Changed in version 3.15
      Added the *serializer* and *deserializer* parameters.

**`DbfilenameShelf(filename, flag='c', protocol=None, \`**

                           writeback=False, *, serializer=None, \
                           deserializer=None)

   A subclass of `Shelf` which accepts a *filename* instead of a dict-like
   object.  The underlying file will be opened using `dbm.open`.  By
   default, the file will be created and opened for both read and write.  The
   optional *flag* parameter has the same interpretation as for the
   `.open` function.  The optional *protocol*, *writeback*, *serializer*
   and *deserializer* parameters have the same interpretation as in
   `shelve.open`.

   Changed in version 3.15
      Added the *serializer* and *deserializer* parameters.

---
Source: Python documentation, https://docs.python.org/3/library/shelve.html. Licence: PSF License 2, examples 0BSD.

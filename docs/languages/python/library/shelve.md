# shelve --- Python object persistence

**`shelve`**

**Source code:** `Lib/shelve.py`

--------------

A "shelf" is a persistent, dictionary-like object.  The difference with "dbm"
databases is that the values (not the keys!) in a shelf can be essentially
arbitrary Python objects --- anything that the `pickle` module can handle.
This includes most class instances, recursive data types, and objects containing
lots of shared  sub-objects.  The keys are ordinary strings.

**`open(filename, flag='c', protocol=None, writeback=False, *, \`**

                   serializer=None, deserializer=None)

   Open a persistent dictionary.  The filename specified is the base filename for
   the underlying database.  As a side-effect, an extension may be added to the
   filename and more than one file may be created.  By default, the underlying
   database file is opened for reading and writing.  The optional *flag* parameter
   has the same interpretation as the *flag* parameter of `dbm.open`.

   By default, pickles created with `pickle.DEFAULT_PROTOCOL` are used
   to serialize values.  The version of the pickle protocol can be specified
   with the *protocol* parameter.

   Because of Python semantics, a shelf cannot know when a mutable
   persistent-dictionary entry is modified.  By default modified objects are
   written *only* when assigned to the shelf (see `shelve-example`).  If the
   optional *writeback* parameter is set to `True`, all entries accessed are also
   cached in memory, and written back on `Shelf.sync` and
   `Shelf.close`; this can make it handier to mutate mutable entries in
   the persistent dictionary, but, if many entries are accessed, it can consume
   vast amounts of memory for the cache, and it can make the close operation
   very slow since all accessed entries are written back (there is no way to
   determine which accessed entries are mutable, nor which ones were actually
   mutated).

   By default, `shelve` uses `pickle.dumps` and `pickle.loads`
   for serializing and deserializing. This can be changed by supplying
   *serializer* and *deserializer*, respectively.

   The *serializer* argument must be a callable which takes an object `obj`
   and the *protocol* as inputs and returns the representation `obj` as a
   `bytes-like object`; the *protocol* value may be ignored by the
   serializer.

   The *deserializer* argument must be a callable which takes a serialized object
   given as a `bytes` object and returns the corresponding object.

   A `ShelveError` is raised if *serializer* is given but *deserializer*
   is not, or vice-versa.

   Changed in version 3.10
      `pickle.DEFAULT_PROTOCOL` is now used as the default pickle
      protocol.

   Changed in version 3.11
      Accepts `path-like object` for filename.

   Changed in version 3.15
      Accepts custom *serializer* and *deserializer* functions in place of
      `pickle.dumps` and `pickle.loads`.

   **Note:**

      Do not rely on the shelf being closed automatically; always call
      `Shelf.close` explicitly when you don't need it any more, or
      use `shelve.open` as a context manager:

```python
with shelve.open('spam') as db:
    db['eggs'] = 'eggs'
```

**Warning:**

   Because the `shelve` module is backed by `pickle`, it is insecure
   to load a shelf from an untrusted source.  Like with pickle, loading a shelf
   can execute arbitrary code.

Shelf objects support most of the methods and operations supported by dictionaries
(except copying, constructors and operators `|` and `|=`).  This eases the
transition from dictionary based scripts to those requiring persistent storage.

Two additional methods are supported:

**`Shelf.sync()`**

   Write back all entries in the cache if the shelf was opened with *writeback*
   set to `True`.  Also empty the cache and synchronize the persistent
   dictionary on disk, if feasible.  This is called automatically when
   `reorganize` is called or the shelf is closed with `close`.

**`Shelf.reorganize()`**

   Calls `sync` and attempts to shrink space used on disk by removing empty
   space resulting from deletions.

   New in version 3.15

**`Shelf.close()`**

   Synchronize and close the persistent *dict* object.  Operations on a closed
   shelf will fail with a `ValueError`.

**See also:**

   [Persistent dictionary recipe](https://code.activestate.com/recipes/576642-persistent-dict-with-multiple-standard-file-format/)
   with widely supported storage formats and having the speed of native
   dictionaries.

---
Source: Python documentation, https://docs.python.org/3/library/shelve.html. Licence: PSF License 2, examples 0BSD.

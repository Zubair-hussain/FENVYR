# Supporting Cyclic Garbage Collection: Querying Garbage Collector State

The C-API provides the following interface for querying information about
the garbage collector.

**`void PyUnstable_GC_VisitObjects(gcvisitobjects_t callback, void *arg)`**

   Run supplied *callback* on all live GC-capable objects. *arg* is passed through to
   all invocations of *callback*.

   **Warning:**
      If new objects are (de)allocated by the callback it is undefined if they
      will be visited.

      Garbage collection is disabled during operation. Explicitly running a collection
      in the callback may lead to undefined behaviour e.g. visiting the same objects
      multiple times or not at all.

   New in version 3.12

**`int (*gcvisitobjects_t)(PyObject *object, void *arg)`**

   Type of the visitor function to be passed to `PyUnstable_GC_VisitObjects`.
   *arg* is the same as the *arg* passed to `PyUnstable_GC_VisitObjects`.
   Return `1` to continue iteration, return `0` to stop iteration. Other return
   values are reserved for now so behavior on returning anything else is undefined.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/c-api/gcsupport.html. Licence: PSF License 2, examples 0BSD.

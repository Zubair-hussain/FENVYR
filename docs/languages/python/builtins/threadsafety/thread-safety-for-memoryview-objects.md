# Thread Safety Guarantees: Thread safety for memoryview objects

`memoryview` objects provide access to the internal data of an
underlying object without copying. Thread safety depends on both the
memoryview itself and the underlying buffer exporter.

The memoryview implementation uses atomic operations to track its own
exports in the `free-threaded build`. Creating and
releasing a memoryview are thread-safe. Attribute access (e.g.,
`memoryview.shape`, `memoryview.format`) reads fields that
are immutable for the lifetime of the memoryview, so concurrent reads
are safe as long as the memoryview has not been released.

However, the actual data accessed through the memoryview is owned by the
underlying object. Concurrent access to this data is only safe if the
underlying object supports it:

* For immutable objects like `bytes`, concurrent reads through
  multiple memoryviews are safe.

* For mutable objects like `bytearray`, reading and writing the
  same memory region from multiple threads without external
  synchronization is not safe and may result in data corruption.
  Note that even read-only memoryviews of mutable objects do not
  prevent data races if the underlying object is modified from
  another thread.

```python
# NOT safe: concurrent writes to the same buffer
data = bytearray(1000)
view = memoryview(data)
# Thread 1: view[0:500] = b'x' * 500
# Thread 2: view[0:500] = b'y' * 500
```

```python
# Safe: use a lock for concurrent access
import threading
lock = threading.Lock()
data = bytearray(1000)
view = memoryview(data)

with lock:
    view[0:500] = b'x' * 500
```

Resizing or reallocating the underlying object (such as calling
`bytearray.resize`) while a memoryview is exported raises
`BufferError`. This is enforced regardless of threading.

In the `free-threaded build`, `memoryview.release` is
thread-safe. If another thread has an in-flight operation on the memoryview
when it is released, the underlying buffer may remain exported until that
operation completes. Restrictions on the exporter, such as prohibiting
resizing, remain in effect until then.

For read-heavy workloads that share an underlying object across threads,
creating a separate memoryview of that object in each thread may improve
performance.

---
Source: Python documentation, https://docs.python.org/3/builtins/threadsafety.html. Licence: PSF License 2, examples 0BSD.

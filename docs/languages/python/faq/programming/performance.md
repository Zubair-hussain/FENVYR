# Programming FAQ: Performance

### My program is too slow. How do I speed it up?

That's a tough one, in general.  First, here is a list of things to
remember before diving further:

* Performance characteristics vary across Python implementations.  This FAQ
  focuses on `CPython`.
* Behaviour can vary across operating systems, especially when talking about
  I/O or multi-threading.
* You should always find the hot spots in your program *before* attempting to
  optimize any code (see the `profile` module).
* Writing benchmark scripts will allow you to iterate quickly when searching
  for improvements (see the `timeit` module).
* It is highly recommended to have good code coverage (through unit testing
  or any other technique) before potentially introducing regressions hidden
  in sophisticated optimizations.

That being said, there are many tricks to speed up Python code.  Here are
some general principles which go a long way towards reaching acceptable
performance levels:

* Making your algorithms faster (or changing to faster ones) can yield
  much larger benefits than trying to sprinkle micro-optimization tricks
  all over your code.

* Use the right data structures.  Study documentation for the `bltin-types`
  and the `collections` module.

* When the standard library provides a primitive for doing something, it is
  likely (although not guaranteed) to be faster than any alternative you
  may come up with.  This is doubly true for primitives written in C, such
  as builtins and some extension types.  For example, be sure to use
  either the `list.sort` built-in method or the related `sorted`
  function to do sorting (and see the `sortinghowto` for examples
  of moderately advanced usage).

* Abstractions tend to create indirections and force the interpreter to work
  more.  If the levels of indirection outweigh the amount of useful work
  done, your program will be slower.  You should avoid excessive abstraction,
  especially under the form of tiny functions or methods (which are also often
  detrimental to readability).

If you have reached the limit of what pure Python can allow, there are tools
to take you further away.  For example, [Cython](https://cython.org) can
compile a slightly modified version of Python code into a C extension, and
can be used on many different platforms.  Cython can take advantage of
compilation (and optional type annotations) to make your code significantly
faster than when interpreted.  If you are confident in your C programming
skills, you can also `write a C extension module`
yourself.

**See also:**
   The wiki page devoted to [performance tips](https://wiki.python.org/moin/PythonSpeed/PerformanceTips).

### What is the most efficient way to concatenate many strings together?

`str` and `bytes` objects are immutable, therefore concatenating
many strings together is inefficient as each concatenation creates a new
object.  In the general case, the total runtime cost is quadratic in the
total string length.  See `time-complexity` for more information.

To accumulate many `str` objects, the recommended idiom is to place
them into a list and call `str.join` at the end:

```python
chunks = []
for s in my_strings:
    chunks.append(s)
result = ''.join(chunks)
```

(Another reasonably efficient idiom is to use `io.StringIO`.)

To accumulate many `bytes` objects, the recommended idiom is to extend
a `bytearray` object using in-place concatenation (the `+=` operator):

```python
result = bytearray()
for b in my_bytes_objects:
    result += b
```

---
Source: Python documentation, https://docs.python.org/3/faq/programming.html. Licence: PSF License 2, examples 0BSD.

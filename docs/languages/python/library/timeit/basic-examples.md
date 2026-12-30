# timeit --- Measure execution time of small code snippets: Basic examples

The following example shows how the `timeit-command-line-interface`
can be used to compare three different expressions:

```shell-session
$ python -m timeit "'-'.join(str(n) for n in range(100))"
10000 loops, best of 5: 30.2 usec per loop
$ python -m timeit "'-'.join([str(n) for n in range(100)])"
10000 loops, best of 5: 27.5 usec per loop
$ python -m timeit "'-'.join(map(str, range(100)))"
10000 loops, best of 5: 23.2 usec per loop
```

This can be achieved from the `python-interface` with:

```python
>>> import timeit
>>> timeit.timeit('"-".join(str(n) for n in range(100))', number=10000)
0.3018611848820001
>>> timeit.timeit('"-".join([str(n) for n in range(100)])', number=10000)
0.2727368790656328
>>> timeit.timeit('"-".join(map(str, range(100)))', number=10000)
0.23702679807320237
```

A callable can also be passed from the `python-interface`:

```python
>>> timeit.timeit(lambda: "-".join(map(str, range(100))), number=10000)
0.19665591977536678
```

Note however that `.timeit` will automatically determine the number of
repetitions only when the command-line interface is used.  In the
`timeit-examples` section you can find more advanced examples.

---
Source: Python documentation, https://docs.python.org/3/library/timeit.html. Licence: PSF License 2, examples 0BSD.

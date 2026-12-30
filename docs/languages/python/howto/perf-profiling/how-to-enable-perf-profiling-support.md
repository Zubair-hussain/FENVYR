# Python support for the perf map compatible profilers: How to enable perf profiling support

`perf` profiling support can be enabled either from the start using
the environment variable `PYTHONPERFSUPPORT` or the
or dynamically using `sys.activate_stack_trampoline` and
`sys.deactivate_stack_trampoline`.

The `sys` functions take precedence over the `-X` option,
the `-X` option takes precedence over the environment variable.

Example, using the environment variable:

```python
$ PYTHONPERFSUPPORT=1 perf record -F 9999 -g -o perf.data python my_script.py
$ perf report -g -i perf.data
```

Example, using the `-X` option:

```python
$ perf record -F 9999 -g -o perf.data python -X perf my_script.py
$ perf report -g -i perf.data
```

Example, using the `sys` APIs in file `example.py`:

```python
import sys

sys.activate_stack_trampoline("perf")
do_profiled_stuff()
sys.deactivate_stack_trampoline()

non_profiled_stuff()
```

...then::

   $ perf record -F 9999 -g -o perf.data python ./example.py
   $ perf report -g -i perf.data

---
Source: Python documentation, https://docs.python.org/3/howto/perf_profiling.html. Licence: PSF License 2, examples 0BSD.

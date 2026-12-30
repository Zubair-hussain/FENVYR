# Python support for the perf map compatible profilers: How to work without frame pointers

If you are working with a Python interpreter that has been compiled without
frame pointers, you can still use the `perf` profiler, but the overhead will be
a bit higher because Python needs to generate unwinding information for every
Python function call on the fly. Additionally, `perf` will take more time to
process the data because it will need to use the DWARF debugging information to
unwind the stack and this is a slow process.

To enable this mode, you can use the environment variable
`PYTHON_PERF_JIT_SUPPORT` or the `-X perf_jit` option,
which will enable the JIT mode for the `perf` profiler.

**Note:**

    Due to a bug in the `perf` tool, only `perf` versions higher than v6.8
    will work with the JIT mode.  The fix was also backported to the v6.7.2
    version of the tool.

    Note that when checking the version of the `perf` tool (which can be done
    by running `perf version`) you must take into account that some distros
    add some custom version numbers including a `-` character.  This means
    that `perf 6.7-3` is not necessarily `perf 6.7.3`.

When using the perf JIT mode, you need an extra step before you can run ``perf
report`. You need to call the `perf inject`` command to inject the JIT
information into the `perf.data` file.:

```python
$ perf record -F 9999 -g -k 1 --call-graph dwarf -o perf.data python -Xperf_jit my_script.py
$ perf inject -i perf.data --jit --output perf.jit.data
$ perf report -g -i perf.jit.data
```

or using the environment variable:

```python
$ PYTHON_PERF_JIT_SUPPORT=1 perf record -F 9999 -g --call-graph dwarf -o perf.data python my_script.py
$ perf inject -i perf.data --jit --output perf.jit.data
$ perf report -g -i perf.jit.data
```

`perf inject --jit` command will read `perf.data`,
automatically pick up the perf dump file that Python creates (in
`/tmp/jit-$PID.dump`), and then create `perf.jit.data` which merges all the
JIT information together. It should also create a lot of `jitted-XXXX-N.so`
files in the current directory which are ELF images for all the JIT trampolines
that were created by Python.

**Warning:**
    When using `--call-graph dwarf`, the `perf` tool will take
    snapshots of the stack of the process being profiled and save the
    information in the `perf.data` file. By default, the size of the stack dump
    is 8192 bytes, but you can change the size by passing it after
    a comma like `--call-graph dwarf,16384`.

    The size of the stack dump is important because if the size is too small
    `perf` will not be able to unwind the stack and the output will be
    incomplete. On the other hand, if the size is too big, then `perf` won't
    be able to sample the process as frequently as it would like as the overhead
    will be higher.

    The stack size is particularly important when profiling Python code compiled
    with low optimization levels (like `-O0`), as these builds tend to have
    larger stack frames. If you are compiling Python with `-O0` and not seeing
    Python functions in your profiling output, try increasing the stack dump
    size to 65528 bytes (the maximum):

```python
$ perf record -F 9999 -g -k 1 --call-graph dwarf,65528 -o perf.data python -Xperf_jit my_script.py
```

    Different compilation flags can significantly impact stack sizes:

    - Builds with `-O0` typically have much larger stack frames than those with `-O1` or higher
    - Adding optimizations (`-O1`, `-O2`, etc.) typically reduces stack size
    - Frame pointers (`-fno-omit-frame-pointer`) generally provide more reliable stack unwinding

---
Source: Python documentation, https://docs.python.org/3/howto/perf_profiling.html. Licence: PSF License 2, examples 0BSD.

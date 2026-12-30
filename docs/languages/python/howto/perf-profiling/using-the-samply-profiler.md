# Python support for the perf map compatible profilers: Using the samply profiler

samply is a modern profiler that can be used as an alternative to perf.
It uses the same perf map files that Python generates, making it compatible
with Python's profiling support. samply is particularly useful on macOS
where perf is not available.

To use samply with Python, first install it following the instructions at
https://github.com/mstange/samply, then run:

```python
$ samply record PYTHONPERFSUPPORT=1 python my_script.py
```

This will open a web interface where you can analyze the profiling data
interactively. The advantage of samply is that it provides a modern
web-based interface for analyzing profiling data and works on both Linux
and macOS.

On macOS, samply support requires Python 3.15 or later. Also on macOS, samply
can't profile signed Python executables due to restrictions by macOS. You can
profile with Python binaries that you've compiled yourself, or which are
unsigned or locally-signed (such as anything installed by Homebrew). In
order to attach to running processes on macOS, run `samply setup` once (and
every time samply is updated) to self-sign the samply binary.

---
Source: Python documentation, https://docs.python.org/3/howto/perf_profiling.html. Licence: PSF License 2, examples 0BSD.

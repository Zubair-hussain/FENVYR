# profiling.sampling --- Statistical profiler

**`profiling.sampling`**

New in version 3.15

**Source code:** `Lib/profiling/sampling/`

--------------

The `profiling.sampling` module, named **Tachyon**, provides statistical
profiling of Python programs through periodic stack sampling. Tachyon can
run scripts directly or attach to any running Python process without requiring
code changes or restarts. Because sampling occurs externally to the target
process, overhead is virtually zero, making Tachyon suitable for both
development and production environments.

Tachyon follows earlier work on external sampling profilers such as
[Austin](https://github.com/P403n1x87/austin),
[py-spy](https://github.com/benfred/py-spy),
[Pyflame](https://github.com/uber-archive/pyflame), and
[rbspy](https://github.com/rbspy/rbspy). We thank their authors and the wider
profiling community for their work and ideas.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.sampling.html. Licence: PSF License 2, examples 0BSD.

# Using Python on Unix platforms: Building Python

**See also:**

   If you want to contribute to CPython, refer to the
   [devguide](https://devguide.python.org/getting-started/setup-building/),
   which includes build instructions and other tips on setting up environment.

If you want to compile CPython yourself, first thing you should do is get the
[source](https://www.python.org/downloads/source/). You can download either the
latest release's source or grab a fresh [clone](https://devguide.python.org/setup/#get-the-source-code).
You will also need to install the `build requirements`.

The build process consists of the usual commands:

```python
./configure
make
make install
```

`Configuration options` and caveats for specific Unix
platforms are extensively documented in the `README.rst` file in the
root of the Python source tree.

**Warning:**

   `make install` can overwrite or masquerade the `python3` binary.
   `make altinstall` is therefore recommended instead of `make install`
   since it only installs `{exec_prefix}/bin/python{version}`.

---
Source: Python documentation, https://docs.python.org/3/using/unix.html. Licence: PSF License 2, examples 0BSD.

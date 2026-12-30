# zipapp --- Manage executable Python zip archives: Basic Example

The following example shows how the `zipapp-command-line-interface`
can be used to create an executable archive from a directory containing
Python code.  When run, the archive will execute the `main` function from
the module `myapp` in the archive.

```shell-session
$ python -m zipapp myapp -m "myapp:main"
$ python myapp.pyz
<output from myapp>
```

---
Source: Python documentation, https://docs.python.org/3/library/zipapp.html. Licence: PSF License 2, examples 0BSD.

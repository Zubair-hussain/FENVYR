# Using Python on Unix platforms: Miscellaneous

To easily use Python scripts on Unix, you need to make them executable,
e.g. with

```shell-session
$ chmod +x script
```

and put an appropriate Shebang line at the top of the script.  A good choice is
usually

```python
#!/usr/bin/env python3
```

which searches for the Python interpreter in the whole `PATH`.  However,
some Unices may not have the `env` command, so you may need to hardcode
`/usr/bin/python3` as the interpreter path.

To use shell commands in your Python scripts, look at the `subprocess` module.

---
Source: Python documentation, https://docs.python.org/3/using/unix.html. Licence: PSF License 2, examples 0BSD.

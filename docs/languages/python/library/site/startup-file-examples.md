# site --- Site-specific configuration hook: Startup file examples

For example, suppose `sys.prefix` and `sys.exec_prefix` are set to
`/usr/local`.  The Python X.Y library is then installed in
`/usr/local/lib/python{X.Y}`.  Suppose this has
a subdirectory `/usr/local/lib/python{X.Y}/site-packages` with three
sub-subdirectories, `foo`, `bar` and `spam`, and two path
configuration files, `foo.pth` and `bar.pth`.  Assume
`foo.pth` contains the following:

```python
# foo package configuration

foo
bar
bletch
```

and `bar.pth` contains:

```python
# bar package configuration

bar
```

Then the following version-specific directories are added to
`sys.path`, in this order:

```python
/usr/local/lib/pythonX.Y/site-packages/bar
/usr/local/lib/pythonX.Y/site-packages/foo
```

Note that `bletch` is omitted because it doesn't exist; the `bar`
directory precedes the `foo` directory because `bar.pth` comes
alphabetically before `foo.pth`; and `spam` is omitted because it is
not mentioned in either path configuration file.

Let's say that there is also a `foo.start` file containing the
following:

```python
# foo package startup code

foo.submod:initialize
```

Now, after `sys.path` has been extended as above, and before Python turns
control over to user code, the `foo.submod` module is imported and the
`initialize()` function from that module is called.

---
Source: Python documentation, https://docs.python.org/3/library/site.html. Licence: PSF License 2, examples 0BSD.

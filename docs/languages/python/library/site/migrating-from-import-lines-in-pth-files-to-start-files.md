# site --- Site-specific configuration hook: Migrating from import lines in .pth files to .start files

If your package currently ships a `{name}.pth` file, you can keep all
`sys.path` extension lines unchanged.  Only `import` lines need to be
migrated.

To migrate, create a callable (taking zero arguments) within an importable
module in your package.  Reference it as a `pkg.mod:callable` entry point
in a matching `{name}.start` file.  Move everything on your `import`
line after the first semi-colon into the `callable()` function.

If your package must straddle older Pythons that do not support `829`
and newer Pythons that do, change the `import` lines in your
`{name}.pth` to use the following form:

```python
import pkg.mod; pkg.mod.callable()
```

Older Pythons will execute these `import` lines, while newer Pythons will
ignore them in favor of the `{name}.start` file.  After the straddling
period, remove all `import` lines from your `.pth` files.

---
Source: Python documentation, https://docs.python.org/3/library/site.html. Licence: PSF License 2, examples 0BSD.

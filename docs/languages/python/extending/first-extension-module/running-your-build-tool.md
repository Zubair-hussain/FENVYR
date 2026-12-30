# Your first C API extension module: Running your build tool

With only the includes in place, your extension won't do anything.
Still, it's a good time to compile it and try to import it.
This will ensure that your build tool works, so that you can make
and test incremental changes as you follow the rest of the text.

CPython itself does not come with a tool to build extension modules;
it is recommended to use a third-party project for this.
In this tutorial, we'll use meson-python.
(If you want to use another one, see `first-extension-other-tools`.)

`meson-python` requires defining a "project" using two extra files.

First, add `pyproject.toml` with these contents:

```toml
[build-system]
build-backend = 'mesonpy'
requires = ['meson-python']

[project]
# Placeholder project information
# (change this before distributing the module)
name = 'sampleproject'
version = '0'
```

Then, create `meson.build` containing the following:

```meson
project('sampleproject', 'c')

py = import('python').find_installation(pure: false)

py.extension_module(
   'spam',          # name of the importable Python module
   'spammodule.c',  # the C source file
   install: true,
)
```

**Note:**

   See the meson-python documentation <meson-python_> for details on
   configuration.

Now, build install the *project in the current directory* (`.`) via `pip`:

```sh
python -m pip -v install .
```

The `-v` (`--verbose`) option causes `pip` to show the output from
the compiler, which is often useful during development.

**Tip:**

   If you don't have `pip` installed, run `python -m ensurepip`,
   preferably in a `virtual environment`.
   (Or, if you prefer another tool that can build and install
   `pyproject.toml`-based projects, use that.)

Note that you will need to run this command again every time you change your
extension.
Unlike Python, C has an explicit compilation step.

When your extension is compiled and installed, start Python and try to
import it.
This should fail with the following exception:

```python
>>> import spam
Traceback (most recent call last):
   ...
ImportError: dynamic module does not define module export function (PyModExport_spam or PyInit_spam)
```

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.

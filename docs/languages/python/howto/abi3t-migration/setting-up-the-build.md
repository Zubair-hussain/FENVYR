# Migrating to Stable ABI for free threading (abi3t): Setting up the build

If you use a build tool, search its documentation for "`abi3t`", and follow
any instructions to select the ABI.
For reference, here are direct links for several popular build tools:

- [meson-python](https://mesonbuild.com/meson-python/how-to-guides/limited-api.html#the-abi3t-stable-abi)
- [scikit-build-core](https://scikit-build-core.readthedocs.io/en/stable/configuration/#customizing-the-output-wheel)
- [Maturin](https://www.maturin.rs/bindings#py_limited_apiabi3)

You may want to verify that the tool set the right flag by temporarily adding the
following just after `#include <Python.h>`:

```python
#if Py_TARGET_ABI3T+0 < 0x30f0000
#error "abi3t define is not set!"
#endif
```

This should result in a different error than "`abi3t` define is not set". (If you get no error at all, either the module is already ported or you're not compiling the code you changed.)

**See also:**

   [Building and distributing abi3t extensions](https://py-free-threading.github.io/abi3t/):
   Build configuration and wheel testing examples in the community-maintained
   Python Free-Threading Guide.

**Note:**

   If your build tool doesn't support `abi3t` yet, set the following macro
   before including `Python.h`:

```python
#define Py_TARGET_ABI3T 0x30f0000
```

   or specify it as a compiler flag, for example:

```python
-DPy_TARGET_ABI3T=0x30f0000
```

   Once your extension builds with this setting, it will be compatible with
   CPython 3.15 and above.

   If you set this macro manually, you will later need to name and tag the
   resulting extension manually as well.
   This is covered in `abi3t-migration-tagging` below.

This guide will ask you to make a series of changes.
After each one, verify that your extension still builds in the original
(non-`abi3t`) configuration, and ideally run tests on all Python
versions you support.
This will ensure that nothing breaks as you are porting.

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.

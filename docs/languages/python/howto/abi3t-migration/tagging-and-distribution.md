# Migrating to Stable ABI for free threading (abi3t): Tagging and distribution

If you are using a build tool with `abi3t` support, your extension is ready,
but you might want to check that it was built correctly.

Extensions built with `abi3t` should have the following extension:

- On Windows: `.pyd` (like any other extension);
- Linux, macOS, and other systems that use the `.so` suffix: `.abi3t.so`
  (**not** `.cpython-315t.so` or `.abi3.so`).
  Note that both free-threaded and non-free-threaded builds will
  load `.abi3t.so` extensions;
- Other systems: consult your distributor, and perhaps update this guide.

If you distribute the extension as a *wheel*, use the following tags:

* Python tag: `cp3{XX}`, where *XX* is the minimum Python version
  the extension is built for.
  (For example, `cp315` if you set `Py_TARGET_ABI3T` to `0x30f0000`.
  See `abi3-compiling` for more values.)
* ABI tag: `abi3.abi3t`. This is a *compressed tag set* that indicates
  support for both non-free-threaded and free-threaded builds.

For example, the wheel filename may look like this:

```text
myproject-1.0-cp315-abi3.abi3t-macosx_11_0_arm64.whl
```

**See also:** [Platform Compatibility Tags](https://packaging.python.org/en/latest/specifications/platform-compatibility-tags/) in the PyPA package distribution metadata.

If the filename or tags are incorrect, fix them.

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.

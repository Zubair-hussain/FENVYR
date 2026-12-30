# C API and ABI Stability: Platform Considerations

ABI stability depends not only on Python, but also on the compiler used,
lower-level libraries and compiler options. For the purposes of
the `Stable ABIs`, these details define a “platform”. They
usually depend on the OS type and processor architecture

It is the responsibility of each particular distributor of Python
to ensure that all Python versions on a particular platform are built
in a way that does not break the Stable ABIs, or the version-specific ABIs.
This is the case with Windows and macOS releases from `python.org` and many
third-party distributors.

---
Source: Python documentation, https://docs.python.org/3/c-api/stable.html. Licence: PSF License 2, examples 0BSD.

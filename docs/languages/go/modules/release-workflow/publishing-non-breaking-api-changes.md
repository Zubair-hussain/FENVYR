# Module release and versioning workflow: Publishing non-breaking API changes

You can make non-breaking changes to your module's public API and publish those
changes in a _minor_ version release.

This version changes the API, but not in a way that breaks calling code. This
might include changes to a module’s own dependencies or the addition of new
functions, methods, struct fields, or types. Even with the changes it includes,
this kind of release guarantees backward compatibility and stability for
existing code that calls the module's functions.

A minor release increments the minor part of the module's version number. For
more, see [Module version numbering](/doc/modules/version-numbers).

In the following example, v1.1.0 is a minor release.

Old version: `v1.0.1`

New version: `v1.1.0`

You publish a minor release by tagging the module code in your repository,
incrementing the minor version number in the tag. For more, see [Publishing a
module](publishing).

---
Source: The Go project, https://go.dev/doc/modules/release-workflow. Licence: BSD 3-Clause, text CC BY 4.0.

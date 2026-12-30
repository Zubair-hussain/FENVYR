# Module release and versioning workflow: Publishing bug fixes

You can publish a release in which the changes are limited to bug fixes. This is
known as a patch release.

A _patch release_ includes only minor changes. In particular, it includes no
changes to the module's public API. Developers of consuming code can upgrade to
this version safely and without needing to change their code.

**Note:** Your patch release should try not to upgrade any of that module's own
transitive dependencies by more than a patch release. Otherwise, someone
upgrading to the patch of your module could wind up accidentally pulling in a
more invasive change to a transitive dependency that they use.

A patch release increments the patch part of the module's version number. For
more see, [Module version numbering](/doc/modules/version-numbers).

In the following example, v1.0.1 is a patch release.

Old version: `v1.0.0`

New version: `v1.0.1`

You publish a patch release by tagging the module code in your repository,
incrementing the patch version number in the tag. For more, see [Publishing a
module](publishing).

---
Source: The Go project, https://go.dev/doc/modules/release-workflow. Licence: BSD 3-Clause, text CC BY 4.0.

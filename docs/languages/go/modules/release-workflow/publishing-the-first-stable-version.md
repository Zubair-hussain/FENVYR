# Module release and versioning workflow: Publishing the first stable version

Your first stable release will have a v1.x.x version number. The first stable
release follows pre-release and v0 releases through which you got feedback,
fixed bugs, and stabilized the module for users.

With a v1 release, you're making the following commitments to developers using
your module:

* They can upgrade to the major version's subsequent minor and patch releases
  without breaking their own code.
* You won't be making further changes to the module's public API -- including
  its function and method signatures -- that break backward compatibility.
* You won't be removing any exported types, which would break backward
  compatibility.
* Future changes to your API (such as adding a new field to a struct) will be
  backward compatible and will be included in a new minor release.
* Bug fixes (such as a security fix) will be included in a patch release or as
  part of a minor release.

**Note:** While your first major version might be a v0 release, a v0 version
does not signal stability or backward compatibility guarantees. As a result,
when you increment from v0 to v1, you needn't be mindful of breaking backward
compatibility because the v0 release was not considered stable.

For more about version numbers, see [Module version numbering](/doc/modules/version-numbers).

Here's an example of a stable version number:

```
v1.0.0
```

You publish a first stable release by tagging the module code in your
repository, specifying a v1 version number in the tag. For more, see [Publishing
a module](publishing).

---
Source: The Go project, https://go.dev/doc/modules/release-workflow. Licence: BSD 3-Clause, text CC BY 4.0.

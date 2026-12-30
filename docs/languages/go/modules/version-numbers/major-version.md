# Module version numbering: Major version

Signals backward-incompatible changes in a module’s public API. This release
carries no guarantee that it will be backward compatible with preceding major
versions.

#### Example

v1.x.x

A v1 or above version number signals that the module is stable for use (with
exceptions for its pre-release versions).

Note that because a version 0 makes no stability or backward compatibility
guarantees, a developer upgrading a module from v0 to v1 is responsible for
adapting to changes that break backward compatibility.

A module developer should increment this number past v1 only when necessary
because the version upgrade represents significant disruption for developers
whose code uses function in the upgraded module. This disruption includes
backward-incompatible changes to the public API, as well as the need for
developers using the module to update the package path wherever they import
packages from the module.

A major version update to a number higher than v1 will also have a new module
path. That's because the module path will have the major version number
appended, as in the following example:

```
module example.com/mymodule/v2 v2.0.0
```

A major version update makes this a new module with a separate history from the
module's previous version. If you're developing modules to publish for others,
see "Publishing breaking API changes" in [Module release and versioning
workflow](release-workflow).

For more on the module directive, see [go.mod reference](gomod-ref).

---
Source: The Go project, https://go.dev/doc/modules/version-numbers. Licence: BSD 3-Clause, text CC BY 4.0.

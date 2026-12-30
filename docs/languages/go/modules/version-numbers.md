# Module version numbering

A module's developer uses each part of a module's version number to signal the
version’s  stability and backward compatibility. For each new release, a
module's release version number specifically reflects the nature of the module's
changes since the preceding release.

When you're developing code that uses external modules, you can use the version
numbers to understand an external module's stability when you're considering an
upgrade. When you're developing your own modules, your version numbers will
signal your modules' stability and backward compatibility to other developers.

This topic describes what module version numbers mean.

**See also**

* When you're using external packages in your code, you can manage those
  dependencies with Go tools. For more, see [Managing dependencies](managing-dependencies).
* If you're developing modules for others to use, you apply a version number
  when you publish the module, tagging the module in its repository. For more,
  see [Publishing a module](publishing).

A released module is published with a version number in the semantic versioning
model, as in the following illustration:

The following table describes how the parts of a version number signify a
module's stability and backward compatibility.

      Version stage
      Example
      Message to developers

      In development
      Automatic pseudo-version number

v0.x.x
      Signals that the module is still in
        development and unstable. This release carries no backward
        compatibility or stability guarantees.

      Major version
      v1.x.x
      Signals backward-incompatible public API
        changes. This release carries no guarantee that it will be
        backward compatible with preceding major versions.

      Minor version
      vx.4.x
      Signals backward-compatible public API
        changes. This release guarantees backward compatibility and
        stability.

      Patch version
      vx.x.1
      Signals changes that don't affect the
        module's public API or its dependencies. This release
        guarantees backward compatibility and stability.

      Pre-release version
      vx.x.x-beta.2
      Signals that this is a pre-release
        milestone, such as an alpha or beta. This release carries no
        stability guarantees.

---
Source: The Go project, https://go.dev/doc/modules/version-numbers. Licence: BSD 3-Clause, text CC BY 4.0.

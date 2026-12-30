# Module version numbering: In development

Signals that the module is still in development and **unstable**. This release
carries no backward compatibility or stability guarantees.

The version number can take one of the following forms:

**Pseudo-version number**

> v0.0.0-20170915032832-14c0d48ead0c

**v0 number**

> v0.x.x

### Pseudo-version number

When a module has not been tagged in its repository, Go tools will generate a
pseudo-version number for use in the go.mod file of code that calls functions in
the module.

**Note:** As a best practice, always allow Go tools to generate the
pseudo-version number rather than creating your own.

Pseudo-versions are useful when a developer of code consuming the module's
functions needs to develop against a commit that hasn't been tagged with a
semantic version tag yet.

A pseudo-version number has three parts separated by dashes, as shown in the
following form:

#### Syntax

_baseVersionPrefix_-_timestamp_-_revisionIdentifier_

#### Parts

* **baseVersionPrefix** (vX.0.0 or vX.Y.Z-0) is a value derived either from a
  semantic version tag that precedes the revision or from vX.0.0 if there is no
  such tag.

* **timestamp** (yymmddhhmmss) is the UTC time the revision was created. In Git,
  this is the commit time, not the author time.

* **revisionIdentifier** (abcdefabcdef) is a 12-character prefix of the commit
  hash, or in Subversion, a zero-padded revision number.

### v0 number

A module published with a v0 number will have a formal semantic version number
with a major, minor, and patch part, as well as an optional pre-release
identifier.

Though a v0 version can be used in production, it makes no stability or backward
compatibility guarantees. In addition, versions v1 and later are allowed to
break backward compatibility for code using the v0 versions. For this reason, a
developer with code consuming functions in a v0 module is responsible for
adapting to incompatible changes until v1 is released.

---
Source: The Go project, https://go.dev/doc/modules/version-numbers. Licence: BSD 3-Clause, text CC BY 4.0.

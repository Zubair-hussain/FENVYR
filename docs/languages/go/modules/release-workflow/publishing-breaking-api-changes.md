# Module release and versioning workflow: Publishing breaking API changes

You can publish a version that breaks backward compatibility by publishing a
_major_ version release.

A major version release doesn't guarantee backward compatibility, typically
because it includes changes to the module's public API that would break code
using the module's previous versions.

Given the disruptive effect a major version upgrade can have on code relying on
the module, you should avoid a major version update if you can. For more about
major version updates, see [Developing a major version update](/doc/modules/major-version).
For strategies to avoid making breaking changes, see the blog post [Keeping your
modules compatible](/blog/module-compatibility).

Where publishing other kinds of versions requires essentially tagging the module
code with the version number, publishing a major version update requires more
steps.

1.  Before beginning development of the new major version, in your repository
    create a place for the new version's source.

    One way to do this is to create a new branch in your repository that is
    specifically for the new major version and its subsequent minor and patch
    versions. For more, see [Managing module source](/doc/modules/managing-source).

1.  In the module's go.mod file, revise the module path to append the new major
    version number, as in the following example:

    ```
    example.com/mymodule/v2
    ```

    Given that the module path is the module's identifier, this change
    effectively creates a new module. It also changes the package path, ensuring
    that developers won't unintentionally import a version that breaks their
    code. Instead, those wanting to upgrade will explicitly replace occurrences
    of the old path with the new one.

1.  In your code, change any package paths where you're importing packages in
    the module you're updating, including packages in the module you're updating.
    You need to do this because you changed your module path.

1.  As with any new release, you should publish pre-release versions to get
    feedback and bug reports before publishing an official release.

1.  Publish the new major version by tagging the module code in your repository,
    incrementing the major version number in the tag -- such as from v1.5.2 to
    v2.0.0.

    For more, see [Publishing a module](/doc/modules/publishing).

---
Source: The Go project, https://go.dev/doc/modules/release-workflow. Licence: BSD 3-Clause, text CC BY 4.0.

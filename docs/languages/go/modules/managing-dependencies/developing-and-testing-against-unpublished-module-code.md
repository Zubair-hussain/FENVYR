# Managing dependencies: Developing and testing against unpublished module code

You can specify that your code should use dependency modules that may not be
published. The code for these modules might be in their respective repositories,
in a fork of those repositories, or on a drive with the current module that
consumes them.

You might want to do this when:

*   You want to make your own changes to an external module's code, such as
    after forking and/or cloning it. For example, you might want to prepare a
    fix to the module, then send it as a pull request to the module's developer.
*   You're building a new module and haven't yet published it, so it's
    unavailable on a repository where the `go get` command can reach it.

### Requiring module code in a local directory

You can specify that the code for a required module is on the same local drive
as the code that requires it. You might find this useful when you are:

*   Developing your own separate module and want to test from the current module.
*   Fixing issues in or adding features to an external module and want to test
    from the current module. (Note that you can also require the external module
    from your own fork of its repository. For more, see [Requiring external
    module code from your own repository fork](#external_fork).)

To tell Go commands to use the local copy of the module's code, use the
`replace` directive in your go.mod file to replace the module path given in a
`require` directive. See the [go.mod reference](/doc/modules/gomod-ref) for
more about directives.

In the following go.mod file example, the current module requires the external
module `example.com/theirmodule`, with a nonexistent version number
(`v0.0.0-unpublished`) used to ensure the replacement works correctly. The
`replace` directive then replaces the original module path with
`../theirmodule`, a directory that is at the same level as the current module's
directory.

```
module example.com/mymodule

go 1.23.0

require example.com/theirmodule v0.0.0-unpublished

replace example.com/theirmodule v0.0.0-unpublished => ../theirmodule
```

When setting up a `require`/`replace` pair, use the
[`go mod edit`](/ref/mod#go-mod-edit) and [`go get`](/ref/mod#go-get) commands
to ensure that requirements described by the file remain consistent:

```
$ go mod edit -replace=example.com/theirmodule@v0.0.0-unpublished=../theirmodule
$ go get example.com/theirmodule@v0.0.0-unpublished
```

**Note:** When you use the replace directive, Go tools don't authenticate
external modules as described in [Adding a dependency](#adding_dependency).

For more about version numbers, see [Module version numbering](/doc/modules/version-numbers).

Go 1.18 adds [workspace mode](/blog/get-familiar-with-workspaces) to Go, which
lets you work on multiple modules simultaneously. See [Tutorial: Getting started
with multi-module workspaces](/doc/tutorial/workspaces).

### Requiring external module code from your own repository fork

When you have forked an external module's repository (such as to fix an issue in
the module's code or to add a feature), you can have Go tools use your fork for
the module's source. This can be useful for testing changes from your own code.
(Note that you can also require the module code in a directory that's on the
local drive with the module that requires it. For more, see [Requiring module
code in a local directory](#local_directory).)

You do this by using a `replace` directive in your go.mod file to replace the
external module's original module path with a path to the fork in your
repository. This directs Go tools to use the replacement path (the fork's
location) when compiling, for example, while allowing you to leave `import`
statements unchanged from the original module path.

For more about the `replace` directive, see the [go.mod file
reference](gomod-ref).

In the following go.mod file example, the current module requires the external
module `example.com/theirmodule`. The `replace` directive then replaces the
original module path with `example.com/myfork/theirmodule`, a fork of the
module's own repository.

```
module example.com/mymodule

go 1.23.0

require example.com/theirmodule v1.2.3

replace example.com/theirmodule v1.2.3 => example.com/myfork/theirmodule v1.2.3-fixed
```

When setting up a `require`/`replace` pair, use Go tool commands to ensure that
requirements described by the file remain consistent. Use the [`go
list`](/ref/mod#go-list-m) command to get the version in use by the current
module. Then use the [`go mod edit`](/ref/mod#go-mod-edit) command to replace
the required module with the fork:

```
$ go list -m example.com/theirmodule
example.com/theirmodule v1.2.3
$ go mod edit -replace=example.com/theirmodule@v1.2.3=example.com/myfork/theirmodule@v1.2.3-fixed
```

**Note:** When you use the `replace` directive, Go tools don't authenticate
external modules as described in [Adding a dependency](#adding_dependency).

For more about version numbers, see [Module version numbering](/doc/modules/version-numbers).

---
Source: The Go project, https://go.dev/doc/modules/managing-dependencies. Licence: BSD 3-Clause, text CC BY 4.0.

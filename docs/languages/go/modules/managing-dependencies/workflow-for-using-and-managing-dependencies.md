# Managing dependencies: Workflow for using and managing dependencies

You can get and use useful packages with Go tools. On
[pkg.go.dev](https://pkg.go.dev), you can search for packages you might find
useful, then use the `go` command to import those packages into your own code to
call their functions.

The following lists the most common dependency management steps. For more about
each, see the sections in this topic.

1. [Locate useful packages](#locating_packages) on [pkg.go.dev](https://pkg.go.dev).
1. [Import the packages](#locating_packages) you want in your code.
1. Add your code to a module for dependency tracking (if it isn't in a module
    already). See [Enabling dependency tracking](#enable_tracking)
1. [Add external packages as dependencies](#adding_dependency) so you can manage
    them.
1. [Upgrade or downgrade dependency versions](#upgrading) as needed over time.

---
Source: The Go project, https://go.dev/doc/modules/managing-dependencies. Licence: BSD 3-Clause, text CC BY 4.0.

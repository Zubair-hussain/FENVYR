# Managing dependencies

When your code uses external packages, those packages (distributed as modules)
become dependencies. Over time, you may need to upgrade them or replace them. Go
provides dependency management tools that help you keep your Go applications
secure as you incorporate external dependencies.

This topic describes how to perform tasks to manage dependencies you take on in
your code. You can perform most of these with Go tools. This topic also
describes how to perform a few other dependency-related tasks you might find
useful.

**See also**

*   If you're new to working with dependencies as modules, take a look at the
    [Getting started tutorial](/doc/tutorial/getting-started)
    for a brief introduction.
*   Using the `go` command to manage dependencies helps ensure that your
    requirements remain consistent and the content of your go.mod file is valid.
    For reference on the commands, see [Command go](/cmd/go/).
    You can also get help from the command line by typing `go help`
    _command-name_, as with `go help mod tidy`.
*   Go commands you use to make dependency changes edit your go.mod file. For
    more about the contents of the file, see [go.mod file reference](/doc/modules/gomod-ref).
*   Making your editor or IDE aware of Go modules can make the work of managing
    them easier. For more on editors that support Go, see [Editor plugins and
    IDEs](/doc/editors.html).
*   This topic doesn't describe how to develop, publish, and version modules for
    others to use. For more on that, see [Developing and publishing
    modules](developing).

---
Source: The Go project, https://go.dev/doc/modules/managing-dependencies. Licence: BSD 3-Clause, text CC BY 4.0.

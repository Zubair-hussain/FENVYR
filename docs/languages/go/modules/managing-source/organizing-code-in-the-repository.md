# Managing module source: Organizing code in the repository

You can keep maintenance simple and improve developers' experience with your
module by following the conventions described here. Getting your module code
into a repository is generally as simple as with other code.

The following diagram illustrates a source hierarchy for a simple module with
two packages.

Your initial commit should include files listed in the following table:

      File
      Description

      LICENSE
      The module's license.

      go.mod

Describes the module, including its module
        path (in effect, its name) and its dependencies. For more, see the
        go.mod reference.

The module path will be given in a module directive, such as:

```go
module example.com/mymodule
```

For more about choosing a module path, see
          Managing
          dependencies.

Though you can edit the go.mod file, you'll find it more reliable to
          make changes through `go` commands.

      go.sum

Contains cryptographic hashes that represent
        the module's dependencies. Go tools use these hashes to authenticate
        downloaded modules, attempting to confirm that the downloaded module is
        authentic. Where this confirmation fails, Go will display a security error.

The file will be empty or not present when there are no dependencies.
        You shouldn't edit this file except by using the `go mod tidy`
        command, which removes unneeded entries.

      Package directories and .go sources.
      Directories and .go files that comprise the Go
      packages and sources in the module.

From the command-line, you can create an empty repository, add the files that
will be part of your initial commit, and commit with a message. Here's an
example using git:

```
$ git init
$ git add --all
$ git commit -m "mycode: initial commit"
$ git push
```

---
Source: The Go project, https://go.dev/doc/modules/managing-source. Licence: BSD 3-Clause, text CC BY 4.0.

# Contribution Guide: Miscellaneous topics

This section collects a number of other comments that are
outside the issue/edit/code review/submit process itself.

### Gopls

When working on the main Go repository and using `gopls` with your editor,
the `go` command invoked by `gopls`
must correspond to the version of the source code you are working on.
The `go` command can be built with `make.bash`
and the `bin` directory should be added to your `PATH`.
See Gopls: Advanced topics for additional details.

Complete documentation for Gopls can be found at https://go.dev/gopls.

### Copyright headers

Files in the Go repository don't list author names, both to avoid clutter
and to avoid having to keep the lists up to date.
Instead, your name will appear in the
change log.

New files that you contribute should use the standard copyright header:

```go
// Copyright {{now.UTC.Year}} The Go Authors. All rights reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
```

Files in the repository are copyrighted the year they are added.
Do not update the copyright year on files that you change.

### Troubleshooting mail errors

The most common way that the `git` `codereview` `mail`
command fails is because the e-mail address in the commit does not match the one
that you used during the registration process.

If you see something like...

```go
remote: Processing changes: refs: 1, done
remote:
remote: ERROR:  In commit ab13517fa29487dcf8b0d48916c51639426c5ee9
remote: ERROR:  author email address XXXXXXXXXXXXXXXXXXX
remote: ERROR:  does not match your user account.
```

you need to configure Git for this repository to use the
e-mail address that you registered with.
To change the e-mail address to ensure this doesn't happen again, run:

```go
$ git config user.email email@address.com
```

Then change the commit to use this alternative e-mail address with this command:

```go
$ git commit --amend --author="Author Name <email@address.com>"
```

Then retry by running:

```go
$ git codereview mail
```

### Quickly testing your changes

Running `all.bash` for every single change to the code tree
is burdensome.
Even though it is strongly suggested to run it before
sending a change, during the normal development cycle you may want
to compile and test only the package you are developing.

- In general, you can run `make.bash` instead of `all.bash`
to only rebuild the Go tool chain without running the whole test suite.
Or you
can run `run.bash` to only run the whole test suite without rebuilding
the tool chain.
You can think of `all.bash` as `make.bash`
followed by `run.bash`.

- In this section, we'll call the directory into which you cloned the Go repository `$GOROOT`.
The `go` tool built by `$GOROOT/src/make.bash` will be installed
in `$GOROOT/bin/go` and you
can invoke it to test your code.
For instance, if you
have modified the compiler and you want to test how it affects the
test suite of your own project, just run `go` `test`
using it:

```go
$ cd <MYPROJECTDIR>
$ $GOROOT/bin/go test
```

- If you're changing the standard library, you probably don't need to rebuild
the compiler: you can just run the tests for the package you've changed.
You can do that either with the Go version you normally use, or
with the Go compiler built from your clone (which is
sometimes required because the standard library code you're modifying
might require a newer version than the stable one you have installed).

```go
$ cd $GOROOT/src/crypto/sha1
$ [make changes...]
$ $GOROOT/bin/go test .
```

- If you're modifying the compiler itself, you can just recompile
the `compile` tool (which is the internal binary invoked
by `go` `build` to compile each single package).
After that, you will want to test it by compiling or running something.

```go
$ cd $GOROOT/src
$ [make changes...]
$ $GOROOT/bin/go install cmd/compile
$ $GOROOT/bin/go build [something...]   # test the new compiler
$ $GOROOT/bin/go run [something...]     # test the new compiler
$ $GOROOT/bin/go test [something...]    # test the new compiler
```

The same applies to other internal tools of the Go tool chain,
such as `asm`, `cover`, `link`, and so on.
Just recompile and install the tool using `go`
`install` `cmd/<TOOL>` and then use
the built Go binary to test it.

- In addition to the standard per-package tests, there is a top-level
test suite in `$GOROOT/test` that contains
several black-box and regression tests.
The test suite is run
by `all.bash` but you can also run it manually:

```go
$ $GOROOT/bin/go test cmd/internal/testdir
```

### Specifying a reviewer / CCing others

Unless explicitly told otherwise, such as in the discussion leading
up to sending in the change, it's better not to specify a reviewer.
All changes are automatically CC'ed to the
golang-codereviews@googlegroups.com
mailing list.
If this is your first ever change, there may be a moderation
delay before it appears on the mailing list, to prevent spam.

You can specify a reviewer or CC interested parties
using the `-r` or `-cc` options.
Both accept a comma-separated list of e-mail addresses:

```go
$ git codereview mail -r joe@golang.org -cc mabel@example.com,math-nuts@swtch.com
```

### Synchronize your client

While you were working, others might have submitted changes to the repository.
To update your local branch, run

```go
$ git codereview sync
```

(Under the covers this runs
`git` `pull` `-r`.)

### Reviewing code by others

As part of the review process reviewers can propose changes directly (in the
GitHub workflow this would be someone else attaching commits to a pull request).

Gerrit provides access to commands that will help you import changes proposed
by another developer so you can review/test them locally. From the Gerrit page
for the CL you want to import, open the "⋮" menu, click the "Download patch" link.
Depending on your preferred git workflow, choose the appropriate command. The options
will look something like this:

```go
$ git fetch https://go.googlesource.com/review refs/changes/21/13245/1 && git checkout FETCH_HEAD
```

To revert, change back to the branch you were working in.

### Set up git aliases

The `git-codereview` command can be run directly from the shell
by typing, for instance,

```go
$ git codereview sync
```

but it is more convenient to set up aliases for `git-codereview`'s own
subcommands, so that the above becomes,

```go
$ git sync
```

The `git-codereview` subcommands have been chosen to be distinct from
Git's own, so it's safe to define these aliases.
To install them, copy this text into your
Git configuration file (usually `.gitconfig` in your home directory):

```go
[alias]
	change = codereview change
	gofmt = codereview gofmt
	mail = codereview mail
	pending = codereview pending
	submit = codereview submit
	sync = codereview sync
```

### Sending multiple dependent changes

Advanced users may want to stack up related commits in a single branch.
Gerrit allows for changes to be dependent on each other, forming such a dependency chain.
Each change will need to be approved and submitted separately but the dependency
will be visible to reviewers.

To send out a group of dependent changes, keep each change as a different commit under
the same branch, and then run:

```go
$ git codereview mail HEAD
```

Make sure to explicitly specify `HEAD`, which is usually not required when sending
single changes. More details can be found in the git-codereview documentation.

### Minor Releases

If you want to make a change to a release branch for backporting, see Minor Releases.

---
Source: The Go project, https://go.dev/doc/contribute. Licence: BSD 3-Clause, text CC BY 4.0.

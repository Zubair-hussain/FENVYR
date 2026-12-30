# Contribution Guide: Sending a change via Gerrit

We encourage using Gerrit to send changes for review. While there is a bit of
a learning curve for users who have only used the GitHub workflow, it is the
primary workflow used by contributors to the Go project and is a smoother and
more full-featured workflow.

The following sections give a brief walkthrough of submitting a change via Gerrit.
For more details on interacting with Gerrit, refer to
Gerrit's documentation.
In particular, we recommend reading the
Review UI Overview
and
Basic Gerrit Walkthrough — For GitHub Users pages.

### Overview

This is an overview of the overall process:

- Step 1: Clone the source code from `go.googlesource.com` and
make sure it's stable by compiling and testing it once.

If you're making a change to the
main Go repository:

```go
$ git clone https://go.googlesource.com/go
$ cd go/src
$ ./all.bash                                # compile and test
```

If you're making a change to one of the golang.org/x/... repositories
(golang.org/x/tools,
in this example):

```go
$ git clone https://go.googlesource.com/tools
$ cd tools
$ go test ./...                             # compile and test
```

- Step 2: Prepare changes in a new branch, created from the master branch.
To commit the changes, use `git` `codereview` `change`; that
will create or amend a single commit in the branch.

```go
$ git checkout -b mybranch
$ [edit files...]
$ git add [files...]
$ git codereview change   # create commit in the branch
$ [edit again...]
$ git add [files...]
$ git codereview change   # amend the existing commit with new changes
$ [etc.]
```

- Step 3: Test your changes, either by running the tests in the package
you edited or by re-running `all.bash`.

In the main Go repository:

```go
$ ./all.bash    # recompile and test
```

In a golang.org/x/... repository:

```go
$ go test ./... # recompile and test
```

- Step 4: Send the changes for review to Gerrit using `git`
`codereview` `mail` (which doesn't use e-mail, despite the name).

```go
$ git codereview mail     # send changes to Gerrit
```

- Step 5: After a review, apply changes to the same single commit
and mail them to Gerrit again:

```go
$ [edit files...]
$ git add [files...]
$ git codereview change   # update same commit
$ git codereview mail     # send to Gerrit again
```

The rest of this section describes these steps in more detail.

### Step 1: Clone the source code

In addition to a recent Go installation, you need to have a local copy of the source
checked out from the correct repository.
You can check out the Go source repo onto your local file system anywhere
you want as long as it's outside your `GOPATH`
(defaults to the directory `go` in your home directory).
Clone from `go.googlesource.com` (not GitHub):

Main Go repository:

```go
$ git clone https://go.googlesource.com/go
$ cd go
```

golang.org/x/... repository

(golang.org/x/tools in this example):

```go
$ git clone https://go.googlesource.com/tools
$ cd tools
```

### Step 2: Prepare changes in a new branch

Each Go change must be made in a separate branch, created from the master branch.
You can use
the normal `git` commands to create a branch and add changes to the
staging area:

```go
$ git checkout -b mybranch
$ [edit files...]
$ git add [files...]
```

To commit changes, instead of `git commit`, use `git codereview change`.

```go
$ git codereview change
(open $EDITOR)
```

You can edit the commit description in your favorite editor as usual.
The  `git` `codereview` `change` command
will automatically add a unique Change-Id line near the bottom.
That line is used by Gerrit to match successive uploads of the same change.
Do not edit or delete it.
A Change-Id looks like this:

```go
Change-Id: I2fbdbffb3aab626c4b6f56348861b7909e3e8990
```

The tool also checks that you've
run `go` `fmt` over the source code, and that
the commit message follows the suggested format.

If you need to edit the files again, you can stage the new changes and
re-run `git` `codereview` `change`: each subsequent
run will amend the existing commit while preserving the Change-Id.

Make sure that you always keep a single commit in each branch.
If you add more
commits by mistake, you can use `git` `rebase` to
squash them together
into a single one.

### Step 3: Test your changes

You've written and tested your code, but
before sending code out for review, run all the tests for the whole
tree to make sure the changes don't break other packages or programs.

#### In the main Go repository

For standard library packages, all tests within the package must pass:

```go
$ go test
```

The short test suite for the entire tree can be run with `all.bash`
(To build under Windows use `all.bat`):

```go
$ cd go/src
$ ./all.bash
```

After running for a while and printing a lot of testing output, the command should finish
by printing,

```go
ALL TESTS PASSED
```

You can use `make.bash` instead of `all.bash`
to just build the compiler and the standard library without running the test suite.
Once the `go` tool is built, it will be installed as `bin/go`
under the directory in which you cloned the Go repository, and you can
run it directly from there.
See also
the section on how to test your changes quickly.

#### In the golang.org/x/... repositories

Run the tests for the entire repository
(golang.org/x/tools,
in this example):

```go
$ cd tools
$ go test ./...
```

If you're concerned about the build status,
you can check the Build Dashboard.
Test failures may also be caught by the TryBots in code review.

Some repositories, like
golang.org/x/vscode-go will
have different testing infrastructures, so always check the documentation
for the repository in which you are working. The README file in the root of the
repository will usually have this information.

### Step 4: Send changes for review

Once the change is ready and tested over the whole tree, send it for review.
This is done with the `mail` sub-command which, despite its name, doesn't
directly mail anything; it just sends the change to Gerrit:

```go
$ git codereview mail
```

Gerrit assigns your change a number and URL, which `git` `codereview` `mail` will print, something like:

```go
remote: New Changes:
remote:   https://go-review.googlesource.com/99999 math: improved Sin, Cos and Tan precision for very large arguments
```

If you get an error instead, check the
Troubleshooting mail errors section.

If your change relates to an open GitHub issue and you have followed the
suggested commit message format, the issue will be updated in a few minutes by a bot,
linking your Gerrit change to it in the comments.

### Step 5: Revise changes after a review

Go maintainers will review your code on Gerrit, and you will get notifications via e-mail.
You can see the review on Gerrit and comment on them there.
You can also reply
using e-mail
if you prefer.

If you need to revise your change after the review, edit the files in
the same branch you previously created, add them to the Git staging
area, and then amend the commit with
`git` `codereview` `change`:

```go
$ git codereview change     # amend current commit
(open $EDITOR)
$ git codereview mail       # send new changes to Gerrit
```

If you don't need to change the commit description, just save and exit from the editor.
Remember not to touch the special Change-Id line.

Again, make sure that you always keep a single commit in each branch.
If you add more
commits by mistake, you can use `git rebase` to
squash them together
into a single one.

---
Source: The Go project, https://go.dev/doc/contribute. Licence: BSD 3-Clause, text CC BY 4.0.

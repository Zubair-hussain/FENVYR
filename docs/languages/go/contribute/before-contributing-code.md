# Contribution Guide: Before contributing code

The project welcomes code patches, but to make sure things are well
coordinated you should discuss any significant change before starting
the work.
It's recommended that you signal your intention to contribute in the
issue tracker, either by filing
a new issue or by claiming
an existing one.

### Where to contribute

The Go project consists of the main
go repository, which contains the
source code for the Go language, as well as many golang.org/x/... repositories.
These contain the various tools and infrastructure that support Go. For
example, golang.org/x/pkgsite
is for pkg.go.dev,
golang.org/x/playground
is for the Go playground, and
golang.org/x/tools contains
a variety of Go tools, including the Go language server,
gopls. You can see a
list of all the golang.org/x/... repositories on
go.googlesource.com.

### Check the issue tracker

Whether you already know what contribution to make, or you are searching for
an idea, the issue tracker is
always the first place to go.
Issues are triaged to categorize them and manage the workflow.

The majority of the golang.org/x/... repos also use the main Go
issue tracker. However, a few of these repositories manage their issues
separately, so please be sure to check the right tracker for the repository to
which you would like to contribute.

Most issues will be marked with one of the following workflow labels:

- NeedsInvestigation: The issue is not fully understood
	and requires analysis to understand the root cause.

- NeedsDecision: the issue is relatively well understood, but the
	Go team hasn't yet decided the best way to address it.
	It would be better to wait for a decision before writing code.
	If you are interested in working on an issue in this state,
	feel free to "ping" maintainers in the issue's comments
	if some time has passed without a decision.

- NeedsFix: the issue is fully understood and code can be written
	to fix it.

You can use GitHub's search functionality to find issues to help out with. Examples:

- Issues that need investigation: `is:issue is:open label:NeedsInvestigation`

- Issues that need a fix: `is:issue is:open label:NeedsFix`

- Issues that need a fix and have a suggested change: `is:issue is:open label:NeedsFix ("golang.org/cl" OR "go.dev/cl")`

- Issues that need a fix and do not have a suggested change: `is:issue is:open label:NeedsFix NOT "golang.org/cl" NOT "go.dev/cl"`

### Open an issue for any new problem

Excluding very trivial changes, all contributions should be connected
to an existing issue.
Feel free to open one and discuss your plans.
This process gives everyone a chance to validate the design,
helps prevent duplication of effort,
and ensures that the idea fits inside the goals for the language and tools.
It also checks that the design is sound before code is written;
the code review tool is not the place for high-level discussions.

When planning work, please note that the Go project follows a six-month development cycle
for the main Go repository. The latter half of each cycle is a three-month
feature freeze during which only bug fixes and documentation updates are
accepted. New contributions can be sent during a feature freeze, but they will
not be merged until the freeze is over. The freeze applies to the entire main
repository as well as to the code in golang.org/x/... repositories that is
needed to build the binaries included in the release. See the lists of packages
vendored into
the standard library
and the `go` command.

Significant changes to the language, libraries, or tools
(which includes API changes in the main repo and all golang.org/x repos,
as well as command-line changes to the `go` command)
must go
through the
change proposal process
before they can be accepted.

Sensitive security-related issues (only!) should be reported to security@golang.org.

---
Source: The Go project, https://go.dev/doc/contribute. Licence: BSD 3-Clause, text CC BY 4.0.

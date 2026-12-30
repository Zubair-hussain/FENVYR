# Introduction: Go toolchain switches

For most commands, the workspace's `go.work` or the main module's `go.mod`
will have a `go` line that is at least as new as the `go` line in any module dependency,
due to the version ordering [configuration requirements](#config).
In this case, the startup toolchain selection runs a new enough Go toolchain
to complete the command.

Some commands incorporate new module versions as part of their operation:
`go get` adds new module dependencies to the main module;
`go work use` adds new local modules to the workspace;
`go work sync` resynchronizes a workspace with local modules that may have been updated
since the workspace was created;
`go install package@version` and `go run package@version`
effectively run in an empty main module and add `package@version` as a new dependency.
All these commands may encounter a module with a `go.mod` `go` line
requiring a newer Go version than the currently executed Go version.

When a command encounters a module requiring a newer Go version
and `GOTOOLCHAIN` permits running different toolchains
(it is one of the `auto` or `path` forms),
the `go` command chooses and switches to an appropriate newer toolchain
to continue executing the current command.

Any time the `go` command switches toolchains after startup toolchain selection,
it prints a message explaining why. For example:

	go: module example.com/widget@v1.2.3 requires go >= 1.24rc1; switching to go 1.27.9

As shown in the example, the `go` command may switch to a toolchain
newer than the discovered requirement.
In general the `go` command aims to switch to a supported Go toolchain.

To choose the toolchain, the `go` command first obtains a list of available toolchains.
For the `auto` form, the `go` command downloads a list of available toolchains.
For the `path` form, the `go` command scans the PATH for any executables
named for valid toolchains and uses a list of all the toolchains it finds.
Using that list of toolchains, the `go` command identifies up to three candidates:

 - the latest release candidate of an unreleased Go language version (1.*N*₃rc*R*₃),
 - the latest patch release of the most recently released Go language version (1.*N*₂.*P*₂), and
 - the latest patch release of the previous Go language version (1.*N*₁.*P*₁).

These are the supported Go releases according to Go's [release policy](/doc/devel/release#policy).
Consistent with [minimal version selection](https://research.swtch.com/vgo-mvs),
the `go` command then conservatively uses the candidate with the _minimum_ (oldest)
version that satisfies the new requirement.

For example, suppose `example.com/widget@v1.2.3` requires Go 1.24rc1 or later.
The `go` command obtains the list of available toolchains
and finds that the latest patch releases of the two most recent Go toolchains are
Go 1.28.3 and Go 1.27.9,
and the release candidate Go 1.29rc2 is also available.
In this situation, the `go` command will choose Go 1.27.9.
If `widget` had required Go 1.28 or later, the `go` command would choose Go 1.28.3,
because Go 1.27.9 is too old.
If `widget` had required Go 1.29 or later, the `go` command would choose Go 1.29rc2,
because both Go 1.27.9 and Go 1.28.3 are too old.

Commands that incorporate new module versions that require new Go versions
write the new minimum `go` version requirement to the current workspace's `go.work` file
or the main module's `go.mod` file, updating the `go` line.
For [repeatability](https://research.swtch.com/vgo-principles#repeatability),
any command that updates the `go` line also updates the `toolchain` line
to record its own toolchain name.
The next time the `go` command runs in that workspace or module,
it will use that updated `toolchain` line during [toolchain selection](#select).

For example, `go get example.com/widget@v1.2.3` may print a switching notice
like above and switch to Go 1.27.9.
Go 1.27.9 will complete the `go get` and update the `toolchain` line
to say `toolchain go1.27.9`.
The next `go` command run in that module or workspace will select `go1.27.9`
during startup and will not print any switching message.

In general, if any `go` command is run twice, if the first prints a switching
message, the second will not, because the first also updated `go.work` or `go.mod`
to select the right toolchain at startup.
The exception is the `go install package@version` and `go run package@version` forms,
which run in no workspace or main module and cannot write a `toolchain` line.
They print a switching message every time they need to switch
to a newer toolchain.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.

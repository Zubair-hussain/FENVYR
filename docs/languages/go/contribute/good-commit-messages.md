# Contribution Guide: Good commit messages

Commit messages in Go follow a specific set of conventions,
which we discuss in this section.

Here is an example of a good one:

```go
math: improve Sin, Cos and Tan precision for very large arguments

The existing implementation has poor numerical properties for
large arguments, so use the McGillicutty algorithm to improve
accuracy above 1e10.

The algorithm is described at https://wikipedia.org/wiki/McGillicutty_Algorithm

Fixes #159
```

### First line

The first line of the change description is conventionally a short one-line
summary of the change, prefixed by the primary affected package.

A rule of thumb is that it should be written so to complete the sentence
"This change modifies Go to _____."
That means it does not start with a capital letter, is not a complete sentence,
and actually summarizes the result of the change.

Follow the first line by a blank line.

### Main content

The rest of the description elaborates and should provide context for the
change and explain what it does.
Write in complete sentences with correct punctuation, just like
for your comments in Go.
Don't use HTML, Markdown, or any other markup language.
The text should be wrapped at around 72 columns.
See Commit messages for additional details.

Add any relevant information, such as benchmark data if the change
affects performance.
The benchstat
tool is conventionally used to format
benchmark data for change descriptions.

### Referencing issues

The special notation "Fixes #12345" associates the change with issue 12345 in the
Go issue tracker.
When this change is eventually applied, the issue
tracker will automatically mark the issue as fixed.

If the change is a partial step towards the resolution of the issue,
write "Updates #12345" instead.
This will leave a comment in the issue linking back to the change in
Gerrit, but it will not close the issue when the change is applied.

If you are sending a change against a golang.org/x/... repository, you must use
the fully-qualified syntax supported by GitHub to make sure the change is
linked to the issue in the main repository, not the x/ repository.
Most issues are tracked in the main repository's issue tracker.
The correct form is "Fixes golang/go#159".

---
Source: The Go project, https://go.dev/doc/contribute. Licence: BSD 3-Clause, text CC BY 4.0.

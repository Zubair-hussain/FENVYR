# Contribution Guide: The review process

This section explains the review process in detail and how to approach
reviews after a change has been mailed.

### Common beginner mistakes

When a change is sent to Gerrit, it is usually triaged within a few days.
A maintainer will have a look and provide some initial review that for first-time
contributors usually focuses on basic cosmetics and common mistakes.
These include things like:

- Commit message not following the suggested
format.

- The lack of a linked GitHub issue.
The vast majority of changes
require a linked issue that describes the bug or the feature that the change
fixes or implements, and consensus should have been reached on the tracker
before proceeding with it.
Gerrit reviews do not discuss the merit of the change,
just its implementation.

Only trivial or cosmetic changes will be accepted without an associated issue.

- Change sent during the freeze phase of the development cycle, when the tree
is closed for general changes.
In this case,
a maintainer might review the code with a line such as `R=go1.12`,
which means that it will be reviewed later when the tree opens for a new
development window.
You can add `R=go1.XX` as a comment yourself
if you know that it's not the correct time frame for the change.

### Trybots

After an initial reading of your change, maintainers will trigger trybots,
a cluster of servers that will run the full test suite on several different
architectures.
Most trybots complete in a few minutes, at which point a link will
be posted in Gerrit where you can see the results.

If the trybot run fails, follow the link and check the full logs of the
platforms on which the tests failed.
Try to understand what broke, update your patch to fix it, and upload again.
Maintainers will trigger a new trybot run to see
if the problem was fixed.

Sometimes, the tree can be broken on some platforms for a few hours; if
the failure reported by the trybot doesn't seem related to your patch, go to the
Build Dashboard and check if the same
failure appears in other recent commits on the same platform.
In this case,
feel free to write a comment in Gerrit to mention that the failure is
unrelated to your change, to help maintainers understand the situation.
You can also search GitHub issues for the failing error message
or browse recently updated `watchflakes` issues.
If your change is based on an older commit
or it looks like someone else might have already fixed the problem,
try rebasing to the latest master commit via `git rebase`.

### Reviews

The Go community values very thorough reviews.
Think of each review comment like a ticket: you are expected to somehow "close" it
by acting on it, either by implementing the suggestion or convincing the
reviewer otherwise.

After you update the change, go through the review comments and make sure
to reply to every one.
You can click the "Done" button to reply
indicating that you've implemented the reviewer's suggestion; otherwise,
click on "Reply" and explain why you have not, or what you have done instead.

It is perfectly normal for changes to go through several round of reviews,
with one or more reviewers making new comments every time
and then waiting for an updated change before reviewing again.
This cycle happens even for experienced contributors, so
don't be discouraged by it.

### Voting conventions

As they near a decision, reviewers will apply a Code-Review “vote” to your change.
There are two possible votes:

- +2 The change is approved for being merged.
	Only Go maintainers (also referred to as “approvers”) can cast a +2 vote.

- +1 The change looks good, but either the reviewer is requesting
	minor changes before approving it, or they are not a maintainer and cannot
	approve it, but would like to encourage an approval.

To be submitted, a change must have a Code-Review +2 from a maintainer.

Maintainers can also apply a Hold +1 vote to the change,
to mark a change that should not be submitted now
(for example, because the proposal review
for new API in the change has not completed).

To be submitted, a change must not have any Hold +1 votes from a maintainer.

Finally, to be submitted, a change must have the involvement of two Google employees,
either as the uploader of the change or as a reviewer voting at least Code-Review +1.
This requirement is for compliance and supply chain security reasons.

### Submitting an approved change

When a change is ready, a maintainer will submit the change,
which adds it as a commit to the Gerrit repository.

The two steps (approving and submitting) are separate because in some cases maintainers
may want to approve it but not to submit it right away (for instance,
the tree could be temporarily frozen).

Submitting a change checks it into the repository.
The change description will include a link to the code review,
which will be updated with a link to the change
in the repository.
Since the method used to integrate the changes is Git's "Cherry Pick",
the commit hashes in the repository will be changed by
the submit operation.

If your change has been approved for a few days without being
submitted, feel free to write a comment in Gerrit requesting
submission.

### More information

In addition to the information here, the Go community maintains a CodeReview wiki page.
Feel free to contribute to this page as you learn more about the review process.

---
Source: The Go project, https://go.dev/doc/contribute. Licence: BSD 3-Clause, text CC BY 4.0.

# Contribution Guide: Sending a change via GitHub

Although the Gerrit flow is recommended and better supported,
	contributors that are already familiar with the
	GitHub flow
	are able to use the same process for Go contributions.
	Even though Go maintainers use Gerrit for code review,
	a tool called GerritBot has been created to sync
	GitHub pull requests to Gerrit.

	Open a GitHub pull request as you normally would.
	GerritBot will create a corresponding Gerrit change list (a "CL") and post a link to
	it on your GitHub pull request; updates to the pull request will also
	get reflected in the Gerrit CL.
	When somebody comments on the CL, their comment will be also
	posted in your pull request, so you will get a notification.

	Some things to keep in mind:

- You will need a Gerrit account
		to respond to your reviewers, including to mark feedback as 'Done'
		if implemented as suggested.
		It is a good idea to familiarize yourself with Gerrit, such as by
		skimming the open CLs,
		subscribing to updates on interesting CLs (via the star icon),
		or reviewing or giving a +1 to other people's CLs.

- To update the pull request with new code, just push it to the branch; you can either
		add more commits, or rebase and force-push (both styles are accepted).

- If the request is accepted, all commits will be squashed, and the final
		commit description will be composed by concatenating the pull request's
		title and description.
		The individual commits' descriptions will be discarded.
		See Writing good commit messages for some
		suggestions.

- See the GerritBot FAQ for more details.

---
Source: The Go project, https://go.dev/doc/contribute. Licence: BSD 3-Clause, text CC BY 4.0.

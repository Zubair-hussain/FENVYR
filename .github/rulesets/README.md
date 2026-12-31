# Repository rules

`main.json` is the rule set for the default branch: changes arrive by pull
request and the `gate` check must pass. Repository administrators can bypass it.

Apply it once, or after editing it:

    gh api repos/OWNER/REPO/rulesets --method POST --input .github/rulesets/main.json

## Pausing the checks

If free CI minutes run out or a free trial ends, set the repository variable
`CHECKS_PAUSED` to `true`. The jobs in `ci.yml` are then skipped, `gate` passes
and pull requests can be merged. Delete the variable to turn them on again.

    gh variable set CHECKS_PAUSED --body true

If GitHub cannot start any job at all, an administrator merges by bypass.

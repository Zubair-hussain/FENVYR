# engine/src/watchdog/circuits/secrets.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Privacy: passwords and keys in your environment are hidden from the programs Fenvyr starts. A compiler, a plugin or a model has no use for them.  A command of your own, such as `/fix run npm test`, still gets everything.

## Functions

- [`looks_secret`](../source/engine-watchdog-circuits-secrets-looks-secret.md) `GITHUB_TOKEN`, `AWS_SECRET_ACCESS_KEY` and `DB_PASSWORD`, but not `TOKENIZERS_PARALLELISM`.
- [`hide`](../source/engine-watchdog-circuits-secrets-hide.md) Takes them out of `cmd` and says how many. What Fenvyr set itself stays.

[engine/src/watchdog/circuits/secrets.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/secrets.rs)

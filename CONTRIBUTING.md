# Contributing

Help is welcome, and small changes are the easiest to review.

```powershell
cd engine; cargo test
cd ui; go vet ./...; go test ./...
python bench/run.py --validate
```

**Good first changes**

- An audit rule: add one entry to `plugins/sightaud/rules.json`, with a bad and a good example. The tests pick it up.
- A plugin: a folder with a `plugin.json`. Lesson 11 of the [tutorial](docs/TUTORIAL.md) shows one.
- An entry in `knowledge/errors.md` for an error you had to look up.
- A task in `bench/tasks.py`. Run `--validate` to prove it starts out broken.
- Using it on Linux or macOS, and reporting what breaks. `sh scripts/try.sh ~/.fenvyr/app` checks an installed copy.

**Rules**

- Do not tune prompts on the `heldout` tasks. Use `practice`.
- Never report a benchmark number that nobody measured.
- Nothing may send a user's code to the internet, with two exceptions: a question for a cloud model that the user connected, which only `engine/src/cloud.rs` sends, and a connector the user connected, for a command they typed and the files they named.

**A new version**, for the owner

Every change of the program on `main` becomes a new version by itself once all checks pass: 0.1.3, 0.1.4 and so on. Every installed Fenvyr then asks its user to update. Changes of guides, the site or the videos do not make one. To collect several changes in one version, merge them together.

For a bigger step, such as 0.2.0, write it in `package.json`, `engine/Cargo.toml` and `Cargo.lock`, and push. The numbers in between are only in the tags.

npm wants the very first version to come from a person: `npm login`, then `npm publish` in this folder. After that, let npm trust the workflow, so that no password is stored: `npm trust github fenvyr --repo Zubair-hussain/FENVYR --file npm.yml --allow-publish`.

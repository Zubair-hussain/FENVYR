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
- Nothing may send a user's code to the internet, except a question for a cloud model that the user connected. That path is `engine/src/cloud.rs`, and there is no second one.

**A new version**, for the owner

1. Write the same version in `engine/Cargo.toml` and `package.json`, and let `cargo build` update `Cargo.lock`.
2. Push a tag such as `v0.2.0`. The programs are built, tested and published, and then the npm package.

npm wants the very first version to come from a person: `npm login`, then `npm publish` in this folder. After that, let npm trust the workflow, so that no password is stored: `npm trust github fenvyr --repo Zubair-hussain/FENVYR --file npm.yml --allow-publish`.

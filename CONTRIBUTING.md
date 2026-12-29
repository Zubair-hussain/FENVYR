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
- Nothing may send a user's code to the internet.

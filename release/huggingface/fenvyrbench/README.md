---
license: mit
language: [en]
pretty_name: FenvyrBench
size_categories: [n<1K]
task_categories: [text-generation]
tags: [code, bug-fix, program-repair, benchmark]
configs:
  - config_name: default
    data_files:
      - {split: practice, path: practice.jsonl}
      - {split: heldout, path: heldout.jsonl}
---
# FenvyrBench

36 small programming mistakes in JavaScript, Python, Rust and Go, written for [Fenvyr](https://github.com/Zubair-hussain/FENVYR). Each has a hidden test, so a repair that only *looks* right is counted as wrong.

| Field | Meaning |
|---|---|
| `name`, `lang` | The task and its language |
| `kind` | `check`: a compiler or parser reports it. `test`: it runs but gives the wrong answer |
| `line` | The line of the mistake |
| `code` | The broken file |
| `visible` | A failing test that the tool may see. Empty for `check` tasks |
| `hidden` | More tests, used only to judge the repair. Run them together with `visible` |


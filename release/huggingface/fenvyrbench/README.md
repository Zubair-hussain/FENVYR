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

"""Publishes a trained model with the results that were measured. Usage:

  python release/publish.py SIZE FOLDER HF_OWNER KAGGLE_OWNER [--go]

FOLDER holds what the notebook made. Without --go it only writes the pages into it, to read first.
"""
import json, pathlib, shutil, subprocess, sys

size, folder, hf, kaggle = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4]
P = size.upper(); base, name = f"Qwen/Qwen2.5-Coder-{P}-Instruct", f"fenvyr-coder-{size}"; gguf = f"{name}-q4_k_m.gguf"
exam, train = (json.loads((folder / f).read_text(encoding="utf-8")) for f in ("exam.json", "training.json"))
b, a = exam["before"], exam["after"]
clear = exam["chance"] < .05
verdict = (f"It repairs {'more' if a['all'] > b['all'] else 'fewer'} programs than the model it started from: {a['all']} instead of {b['all']} out of {exam['tasks']}." if clear else
           f"It repaired {a['all']} of {exam['tasks']} programs, and the model it started from {b['all']}. **That difference can be luck** (chance {exam['chance']:.0%}), so do not expect it to be better.")
bench = ""
held = [folder / f"heldout-{m}.json" for m in (f"qwen2.5-coder-{size}", name)]
if all(h.exists() for h in held):
    x, y = (json.loads(h.read_text(encoding="utf-8"))["summary"] for h in held)
    bench = f"| FenvyrBench inside Fenvyr, held-out tasks | {x['fixed']}/{x['tasks']} | {y['fixed']}/{y['tasks']} |\n"
card = f"""---
license: apache-2.0
base_model: {base}
base_model_relation: finetune
datasets: [bigcode/commitpackft, google-research-datasets/mbpp]
pipeline_tag: text-generation
library_name: gguf
tags: [code, bug-fix, program-repair, gguf, llama.cpp, offline, fenvyr]
---
# Fenvyr Coder {P}

A small model that repairs code, on your own computer and without the internet. It is [{base}](https://huggingface.co/{base}), trained further on bug fixes for [Fenvyr](https://github.com/Zubair-hussain/FENVYR), a free coding assistant.

![Programs with a mistake that were really repaired](exam.png)

{verdict}

| Really repaired | {base.split('/')[1]} | This model |
|---|---|---|
| HumanEvalPack, Python | {b['python']} | {a['python']} |
| HumanEvalPack, JavaScript | {b['javascript']} | {a['javascript']} |
{bench}
The training made {exam['newly_right']} programs right that were wrong before, and {exam['newly_wrong']} wrong that were right. A repair counts only if it passes tests that the model does not see. Both models got the same question, in the words that Fenvyr uses, and one try{', and both ran in 4 bits' if size == '7b' else ''}.

## Use it

```sh
npm install -g fenvyr
```

Put `{gguf}` in `~/.fenvyr/models` and start `fenvyr` in your project. It also works with llama.cpp and every program that opens GGUF files.

## How it was made

LoRA (rank 16) on {train['examples']:,} examples, {train['epochs']} time{'s' if train['epochs'] > 1 else ''} through, {train['minutes']:.0f} minutes on two T4 cards on Kaggle. Loss on unseen examples: {train['loss_before']:.3f} before, {train['loss_after']:.3f} after. The examples are small bug-fix commits in C, C++, Rust, Go, JavaScript, React, TypeScript, Python and Java from CommitPackFT (MIT), and Python programs from MBPP (CC-BY-4.0) that were broken on purpose. The [notebook](https://www.kaggle.com/code/{kaggle}/{name.replace('.', '-')}) shows every step.

## Limits

- The exam covers Python and JavaScript. Nothing was measured for C, C++, Java, TypeScript and React.
- The programs in it are short. Real projects are harder.
- It can be wrong and sound sure. Check every change, or let Fenvyr check it with your compiler and tests.
"""
(folder / "README.md").write_text(card, encoding="utf-8", newline="\n")
print(card)
if "--go" not in sys.argv:
    sys.exit("Nothing was published. Read README.md in the folder, then add --go.")

from huggingface_hub import HfApi
api, repo = HfApi(), f"{hf}/{name}"
api.create_repo(repo, exist_ok=True)
for f in (gguf, "exam.png", "exam.json", "training.json", "README.md"):
    api.upload_file(path_or_fileobj=folder / f, path_in_repo=f, repo_id=repo, commit_message=f"Add {f}")
print(f"https://huggingface.co/{repo}")

"""Publishes a trained model with the results that were measured. Usage:

  python release/publish.py SIZE FOLDER HF_OWNER KAGGLE_OWNER [--go hf|kaggle]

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
bench = worse = ""
held = [folder / f"heldout-{m}.json" for m in (f"qwen2.5-coder-{size}", name)]
if all(h.exists() for h in held):
    x, y = (json.loads(h.read_text(encoding="utf-8"))["summary"] for h in held)
    bench = f"| Inside Fenvyr, 24 held-out tasks, several tries | {x['fixed']}/{x['tasks']} | {y['fixed']}/{y['tasks']} |\n"
    less = [n for l, n in (("javascript", "JavaScript"), ("python", "Python"), ("rust", "Rust"), ("go", "Go")) if int(y["by_language"][l].split("/")[0]) < int(x["by_language"][l].split("/")[0])]
    if y["fixed"] < x["fixed"]:
        worse = (f"\n**Inside Fenvyr it did worse.** There it fixed {y['fixed']} of {y['tasks']} held-out tasks, and the model it started from {x['fixed']}. It lost tasks in {' and '.join(less)}. "
                 "So few tasks can differ by luck, but until that is clear Fenvyr keeps using the original model.\n")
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

| Really repaired, one try | {base.split('/')[1]} | This model |
|---|---|---|
| HumanEvalPack, Python | {b['python']} | {a['python']} |
| HumanEvalPack, JavaScript | {b['javascript']} | {a['javascript']} |
{bench}
The training made {exam['newly_right']} programs right that were wrong before, and {exam['newly_wrong']} wrong that were right. A repair counts only if it passes tests that the model does not see. Both models got the same question, in the words that Fenvyr uses, and one try{', and both ran in 4 bits' if size == '7b' else ''}. In the last row, Fenvyr checks each repair with the real compiler or test and may ask again.
{worse}
## Use it

```sh
npm install -g fenvyr
```

Put [{gguf}](https://huggingface.co/{hf}/{name}/resolve/main/{gguf}) into the folder `.fenvyr/models` in your home folder, start `fenvyr` in your project and type `/model {name}`. The file also works with llama.cpp and every program that opens GGUF files.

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
    sys.exit("Nothing was published. Read README.md in the folder, then add --go hf or --go kaggle.")

where = sys.argv[sys.argv.index("--go") + 1]
if where == "hf":
    from huggingface_hub import HfApi
    api, repo = HfApi(), f"{hf}/{name}"
    api.create_repo(repo, exist_ok=True)
    # The page goes last, so nobody finds a page without its file.
    for f in (gguf, "exam.png", "exam.json", "training.json", "README.md"):
        api.upload_file(path_or_fileobj=folder / f, path_in_repo=f, repo_id=repo, commit_message=f"Add {f}")
    print(f"https://huggingface.co/{repo}")
else:
    # On Kaggle both sizes are variations of one model. KAGGLE names the program.
    import os
    run = lambda *a: subprocess.run([os.environ.get("KAGGLE", "kaggle"), "models", *a], check=False)
    body = card.split("---\n", 2)[2]
    picture = f"![Programs with a mistake that were really repaired](https://huggingface.co/{hf}/{name}/resolve/main/exam.png)"
    body = body.replace("![Programs with a mistake that were really repaired](exam.png)", picture)
    up = folder / "kaggle"; shutil.rmtree(up, ignore_errors=True); up.mkdir()
    about = f"""# Fenvyr Coder

Small models that repair code, on your own computer and without the internet. They are Qwen2.5-Coder models (Apache-2.0), trained further on bug fixes for [Fenvyr](https://github.com/Zubair-hussain/FENVYR), a free coding assistant.

Each size has its own page here, with what was measured before and after the training, also where it got worse. The training notebooks are public: [0.5B](https://www.kaggle.com/code/{kaggle}/fenvyr-coder-0-5b) and [1.5B](https://www.kaggle.com/code/{kaggle}/fenvyr-coder-1-5b).
"""
    (up / "model-metadata.json").write_text(json.dumps({"ownerSlug": kaggle, "title": "Fenvyr Coder", "slug": "fenvyr-coder", "subtitle": "Small models that repair code on your own computer", "isPrivate": False, "description": about, "publishTime": "", "provenanceSources": ""}), encoding="utf-8")
    run("create", "-p", str(up))   # says so if it is already there
    (up / "model-instance-metadata.json").write_text(json.dumps({"ownerSlug": kaggle, "modelSlug": "fenvyr-coder", "instanceSlug": size, "framework": "gguf", "overview": f"Fenvyr Coder {P}, one GGUF file in 4 bits (Q4_K_M).", "usage": body, "licenseName": "Apache 2.0", "fineTunable": False, "trainingData": ["https://huggingface.co/datasets/bigcode/commitpackft", "https://huggingface.co/datasets/google-research-datasets/mbpp"], "modelInstanceType": "ExternalVariant", "externalBaseModelUrl": f"https://huggingface.co/{base}"}), encoding="utf-8")
    os.link(folder / gguf, up / gguf)
    run("variations", "create", "-p", str(up))

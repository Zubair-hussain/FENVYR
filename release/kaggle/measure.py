"""Step 3: the exam, for the model before and after the training. HumanEvalPack (MIT) has 164 programs
with a mistake in Python and in JavaScript. A repair counts only if it passes tests the model did not see.
Usage: torchrun --nproc_per_node N measure.py BASE ADAPTER [--four-bit] [--quick]"""
import json, re, sys
from concurrent.futures import ThreadPoolExecutor
import pandas as pd, torch, torch.distributed as dist
from huggingface_hub import hf_hub_download
from peft import PeftModel
from transformers import AutoModelForCausalLM, AutoTokenizer, BitsAndBytesConfig
from common import code_block, question, run

BASE, ADAPTER = sys.argv[1:3]; FOUR, QUICK = "--four-bit" in sys.argv, "--quick" in sys.argv
dist.init_process_group("gloo"); me, world = dist.get_rank(), dist.get_world_size(); torch.cuda.set_device(me)


def tasks(lang, folder):
    rows = pd.read_parquet(hf_hub_download("bigcode/humanevalpack", f"{folder}/test-00000-of-00001.parquet", repo_type="dataset")).to_dict("records")
    def one(r):
        head = (r.get("import") or "") + "\n" + (r.get("test_setup") or "") + "\n"
        bad, good = (r["declaration"] + r[k] for k in ("buggy_solution", "canonical_solution"))
        # A task is used only if its tests really tell the mistake from the solution.
        if not run(lang, head + good + "\n" + r["test"])[0] or run(lang, head + bad + "\n" + r["test"])[0]: return None
        shown = [l.strip() for l in (r.get("example_test") or "").split("\n") if re.match(r"\s*(assert\b|console\.assert)", l)] or [l.strip() for l in r["test"].split("\n") if re.match(r"\s*(assert\b|console\.assert)", l)]
        name = r["entry_point"]; hint, why = shown[0] if shown else "", "AssertionError"
        for t in shown[:6]:
            alias = f"\ncandidate = {name}\n" if lang == "python" else f"\nconst candidate = {name};\n"
            ok, said, _ = run(lang, head + bad + alias + t)
            if not ok: hint, why = t, said; break
        code = bad.strip("\n")
        line = next((i for i, l in enumerate(code.split("\n"), 1) if name in l), 1)
        return {"id": r["task_id"], "lang": lang, "head": head, "test": r["test"], "chat": question(lang, "task.js" if lang == "javascript" else "task.py", code, line, why, "this must hold: " + hint)}
    with ThreadPoolExecutor(4) as ex: return [t for t in ex.map(one, rows[:12] if QUICK else rows) if t]


every = tasks("python", "python") + tasks("javascript", "js"); mine = every[me::world]
tok = AutoTokenizer.from_pretrained(BASE, padding_side="left"); load = dict(dtype=torch.float16, device_map={"": me})
if FOUR: load["quantization_config"] = BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant=True, bnb_4bit_compute_dtype=torch.float16)
model = PeftModel.from_pretrained(AutoModelForCausalLM.from_pretrained(BASE, **load), ADAPTER).eval()


@torch.no_grad()
def answers():
    out = {}
    order = sorted(mine, key=lambda t: len(t["chat"][1]["content"]))
    for i in range(0, len(order), 8):
        part = order[i:i + 8]; x = tok([tok.apply_chat_template(t["chat"], tokenize=False, add_generation_prompt=True) for t in part], return_tensors="pt", padding=True, add_special_tokens=False).to(me)
        y = model.generate(**x, max_new_tokens=640, do_sample=False, temperature=None, top_p=None, top_k=None, repetition_penalty=1.0, pad_token_id=tok.pad_token_id)[:, x["input_ids"].shape[1]:]
        for t, a in zip(part, tok.batch_decode(y, skip_special_tokens=True)): out[(t["lang"], t["id"])] = a
    def right(t): return (t["lang"], t["id"], run(t["lang"], t["head"] + code_block(out[(t["lang"], t["id"])]) + "\n" + t["test"])[0], out[(t["lang"], t["id"])])
    with ThreadPoolExecutor(2) as ex: found = list(ex.map(right, mine))
    all_of_us = [None] * world; dist.all_gather_object(all_of_us, found)
    return [r for part in all_of_us for r in part]


with model.disable_adapter(): before = answers()
after = answers()
if me == 0:
    res = {"tasks": len(every)}
    for name, got in (("before", before), ("after", after)):
        res[name] = {l: f"{sum(r[2] for r in got if r[0] == l)}/{sum(r[0] == l for r in got)}" for l in ("python", "javascript")} | {"all": sum(r[2] for r in got)}
    b, a = ({(r[0], r[1]): r[2] for r in x} for x in (before, after))
    res["newly_right"], res["newly_wrong"] = sum(a[k] and not b[k] for k in b), sum(b[k] and not a[k] for k in b)
    # How likely such a difference is by luck alone (exact sign test).
    from math import comb
    n, k = res["newly_right"] + res["newly_wrong"], max(res["newly_right"], res["newly_wrong"]); res["chance"] = round(min(1, 2 * sum(comb(n, i) for i in range(k, n + 1)) / 2 ** n), 4) if n else 1
    json.dump(res, open("exam.json", "w"), indent=1); json.dump({"before": before, "after": after}, open("answers.json", "w"))
    print(json.dumps(res, indent=1))
dist.barrier(); dist.destroy_process_group()

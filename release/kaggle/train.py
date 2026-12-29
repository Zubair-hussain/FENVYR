"""Step 2: trains a small set of extra weights (LoRA) on every graphics card at once.
Usage: torchrun --nproc_per_node N train.py BASE DATA.jsonl OUT [--four-bit] [--quick]"""
import json, math, os, random, sys, time
import torch, torch.distributed as dist
from peft import LoraConfig, get_peft_model
from transformers import AutoModelForCausalLM, AutoTokenizer, BitsAndBytesConfig

BASE, DATA, OUT = sys.argv[1:4]; FOUR, QUICK = "--four-bit" in sys.argv, "--quick" in sys.argv
dist.init_process_group("nccl"); me, world = dist.get_rank(), dist.get_world_size(); torch.cuda.set_device(me); torch.manual_seed(7)
EPOCHS, LEARN, TOKENS, AT_ONCE = 1 if FOUR else 2, 1e-4, 1024, 2048 if FOUR else 4096
tok = AutoTokenizer.from_pretrained(BASE)


def encode(r):
    ask = tok(tok.apply_chat_template(r["chat"], tokenize=False, add_generation_prompt=True), add_special_tokens=False)["input_ids"]
    answer = tok(f"```{r['lang']}\n{r['answer']}\n```" + tok.eos_token, add_special_tokens=False)["input_ids"]
    # Only the answer is learned, not the question.
    return (ask + answer, [-100] * len(ask) + answer) if len(ask) + len(answer) <= TOKENS else None


rows = [e for e in map(encode, map(json.loads, open(DATA, encoding="utf-8"))) if e]
check, rows = rows[:16 if QUICK else 240], rows[16 if QUICK else 240:]
load = dict(dtype=torch.float16, device_map={"": me}, attn_implementation="sdpa")
if FOUR: load["quantization_config"] = BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant=True, bnb_4bit_compute_dtype=torch.float16)
model = AutoModelForCausalLM.from_pretrained(BASE, **load); model.config.use_cache = False
model.gradient_checkpointing_enable(gradient_checkpointing_kwargs={"use_reentrant": False}); model.enable_input_require_grads()
model = get_peft_model(model, LoraConfig(r=16, lora_alpha=32, lora_dropout=.05, task_type="CAUSAL_LM", target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"]))
own = [p for p in model.parameters() if p.requires_grad]
for p in own:
    p.data = p.data.float(); dist.broadcast(p.data, 0)


def batches(data, seed):
    """Examples of a similar length go together, so little is wasted."""
    rng = random.Random(seed); order = sorted(range(len(data)), key=lambda i: len(data[i][0]) + rng.random() * 40); out, now = [], []
    for i in order:
        if now and (len(now) + 1) * max(len(data[k][0]) for k in now + [i]) > AT_ONCE: out.append(now); now = []
        now.append(i)
    out.append(now); rng.shuffle(out)
    return out


def loss_of(data, ids):
    n = max(len(data[i][0]) for i in ids); pad = tok.pad_token_id
    x = torch.tensor([data[i][0] + [pad] * (n - len(data[i][0])) for i in ids]).cuda(); y = torch.tensor([data[i][1] + [-100] * (n - len(data[i][1])) for i in ids]).cuda()
    mask = torch.tensor([[1] * len(data[i][0]) + [0] * (n - len(data[i][0])) for i in ids]).cuda()
    with torch.autocast("cuda", torch.float16): out = model(input_ids=x, attention_mask=mask).logits
    y = y[:, 1:]; keep = y != -100   # half precision is too coarse for the loss itself
    return torch.nn.functional.cross_entropy(out[:, :-1][keep].float(), y[keep])


@torch.no_grad()
def checked():
    model.eval(); own_sum = torch.zeros(2).cuda()
    for ids in batches(check, 0)[me::world]: own_sum += torch.tensor([loss_of(check, ids).item(), 1.]).cuda()
    dist.all_reduce(own_sum); model.train()
    return (own_sum[0] / own_sum[1]).item()


STEP = 1 if QUICK else 2   # batches per card before the weights move
plan = [b for e in range(EPOCHS) for b in batches(rows, e)]; steps = len(plan) // (world * STEP)
opt = torch.optim.AdamW(own, lr=LEARN, weight_decay=.01); scaler = torch.amp.GradScaler("cuda", init_scale=1024.); began = time.time(); first = checked()
if me == 0: print(len(rows), "examples,", steps, "steps, loss on unseen examples before:", round(first, 4), flush=True)
model.train()
for s in range(steps):
    for g in opt.param_groups: g["lr"] = LEARN * min(1, (s + 1) / 30) * (.55 + .45 * math.cos(math.pi * s / steps))
    total = 0.
    for k in range(STEP):
        l = loss_of(rows, plan[(s * STEP + k) * world + me]) / STEP; scaler.scale(l).backward(); total += l.item()
    for p in own: dist.all_reduce(p.grad); p.grad /= world
    scaler.unscale_(opt); torch.nn.utils.clip_grad_norm_(own, 1.); scaler.step(opt); scaler.update(); opt.zero_grad(set_to_none=True)
    if me == 0 and s % 25 == 0: print(f"step {s:>5}/{steps}  loss {total:.3f}  {time.time() - began:.0f} s", flush=True)
last = checked()
if me == 0:
    model.save_pretrained(OUT); tok.save_pretrained(OUT)
    json.dump({"base": BASE, "examples": len(rows), "epochs": EPOCHS, "loss_before": first, "loss_after": last, "minutes": round((time.time() - began) / 60, 1)}, open("training.json", "w"))
    print("loss on unseen examples after:", round(last, 4), flush=True)
dist.barrier(); dist.destroy_process_group()

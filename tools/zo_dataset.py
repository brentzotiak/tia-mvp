#!/usr/bin/env python3
"""Turn Brent's Claude export into a training set for the Zo voice.

    python3 tools/zo_dataset.py \
        --conversations /tmp/zo/conversations.json \
        --gospel backend/kip-wasm/gospel/zo.md \
        --out ~/agent-state/workspace/zo-dataset

Writes `train.jsonl`, `eval.jsonl` (10% held out), and a `report.md` saying what was
dropped and why. Each line is one conversation in chat form:

    {"messages": [{"role": "system", ...}, {"role": "user", ...}, {"role": "assistant", ...}]}

The Gospel is the system prompt — it shapes the voice; the corpus teaches the phrasing.
Nothing here is uploaded anywhere; the output stays local and out of git.
"""
from __future__ import annotations

import argparse
import json
import os
import random
import re
from pathlib import Path

# Turns below this are noise ("ok", "thanks"), and an exchange with fewer than two
# real pairs teaches nothing.
MIN_CHARS = 40
MIN_PAIRS = 2

# The export carries UI plumbing and tool chatter in the text field.
NOISE = re.compile(r"^(<|\[|file:|attachments?$|\s*$)")


def clean(text: str) -> str:
    text = (text or "").replace("\r", "")
    # Collapse the export's escaped blank runs without touching paragraph structure.
    text = re.sub(r"\n{4,}", "\n\n\n", text)
    return text.strip()


def conversation_to_messages(convo: dict) -> tuple[list[dict], int]:
    raw = convo.get("chat_messages") or []
    turns: list[dict] = []
    dropped = 0
    for message in raw:
        text = clean(message.get("text") or "")
        sender = (message.get("sender") or "").lower()
        if len(text) < MIN_CHARS or NOISE.match(text):
            dropped += 1
            continue
        role = "user" if sender == "human" else "assistant"
        turns.append({"role": role, "content": text})
    # A conversation has to start with the person and alternate sanely; merging
    # consecutive same-role turns keeps the format valid for a chat fine-tune.
    merged: list[dict] = []
    for turn in turns:
        if merged and merged[-1]["role"] == turn["role"]:
            merged[-1]["content"] = f"{merged[-1]['content']}\n\n{turn['content']}"
        else:
            merged.append(dict(turn))
    while merged and merged[0]["role"] != "user":
        merged.pop(0)
    while merged and merged[-1]["role"] != "assistant":
        merged.pop()
    return merged, dropped


def chunk(turns: list[dict], budget: int) -> list[list[dict]]:
    """Windows of whole turns that fit `budget` characters.

    A conversation in this export runs to tens of thousands of characters — far past
    any context window — so each window starts on a person's turn and ends on a reply,
    and no single message is cut in half.
    """
    windows: list[list[dict]] = []
    current: list[dict] = []
    size = 0
    for turn in turns:
        length = len(turn["content"])
        if current and size + length > budget:
            while current and current[-1]["role"] != "assistant":
                current.pop()
            if sum(1 for t in current if t["role"] == "assistant") >= 1:
                windows.append(current)
            current, size = [], 0
        current.append(turn)
        size += length
    while current and current[-1]["role"] != "assistant":
        current.pop()
    if sum(1 for t in current if t["role"] == "assistant") >= 1:
        windows.append(current)
    return windows


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--conversations", required=True)
    parser.add_argument("--gospel", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--system-budget", type=int, default=4000, help="chars of Gospel kept")
    parser.add_argument("--holdout", type=float, default=0.1)
    parser.add_argument("--window", type=int, default=6000, help="characters per training example")
    args = parser.parse_args()

    system = Path(args.gospel).read_text(encoding="utf-8")[: args.system_budget].strip()
    convos = json.loads(Path(args.conversations).read_text(encoding="utf-8"))

    examples: list[dict] = []
    kept_chars = dropped_turns = rejected = 0
    for convo in convos:
        turns, dropped = conversation_to_messages(convo)
        dropped_turns += dropped
        pairs = sum(1 for t in turns if t["role"] == "assistant")
        if pairs < MIN_PAIRS:
            rejected += 1
            continue
        for index, window in enumerate(chunk(turns, args.window)):
            examples.append({
                "messages": [{"role": "system", "content": system}, *window],
                "source": convo.get("uuid", ""),
                "name": convo.get("name", "")[:200],
                "part": index,
            })
            kept_chars += sum(len(t["content"]) for t in window)

    random.Random(7).shuffle(examples)
    cut = int(len(examples) * (1 - args.holdout))
    out = Path(os.path.expanduser(args.out))
    out.mkdir(parents=True, exist_ok=True)
    for name, rows in (("train.jsonl", examples[:cut]), ("eval.jsonl", examples[cut:])):
        with (out / name).open("w", encoding="utf-8") as handle:
            for row in rows:
                handle.write(json.dumps(row, ensure_ascii=False) + "\n")

    report = f"""# Zo dataset — {len(examples)} conversations

- source: `{args.conversations}` ({len(convos)} conversations in the export)
- kept: **{len(examples)}** conversations, {kept_chars/1e6:.2f}M characters of dialogue
- split: {cut} train / {len(examples) - cut} eval (holdout {args.holdout:.0%}, seed 7)
- dropped: {rejected} conversations with fewer than {MIN_PAIRS} replies, {dropped_turns} turns under {MIN_CHARS} chars or UI noise
- system prompt: first {args.system_budget} characters of `{args.gospel}`

Rough token estimate at ~4 chars/token: **{kept_chars/4/1000:.0f}k tokens** of dialogue plus the
system prompt per example. A LoRA on 270-360M at 2-3 epochs is a couple of hours on a 24GB card.
"""
    (out / "report.md").write_text(report, encoding="utf-8")
    print(report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

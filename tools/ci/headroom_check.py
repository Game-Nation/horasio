"""Local check: Headroom compresses repeated tool output (needs pip install headroom-ai)."""
from headroom import compress

lines = ["ERROR line repeated text"] * 200
msgs = [{"role": "user", "content": "check logs"},
        {"role": "tool", "tool_call_id": "1", "content": "\n".join(lines)}]
r = compress(msgs, model="gpt-4o")
print("tokens_before", getattr(r, "tokens_before", None), "tokens_after", getattr(r, "tokens_after", None))

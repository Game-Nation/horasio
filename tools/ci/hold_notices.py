"""Publish one GitHub annotation per row of a hold receipt.

The receipt (srv/mf/RAPORT.txt) holds every row of a multi-jar run, but the
artifact that carries it sits on a blob host this project cannot download, and
the old `grep | head -8` published only the first row. One notice per row,
key lines inside, keeps the whole run readable through the annotations API
within the 50-annotation cap.

Usage: hold_notices.py [path-to-RAPORT]   (default srv/mf/RAPORT.txt)
"""
import re
import sys

KEYS = re.compile(
    r"BOOT:|shard VERDICT|ceruți|consum:|login:|GC:|rust:|Can't keep up: \d"
    r"|OMITTED plugin|pluginuri pe server|procesul a murit|a picat|DESCĂRCARE"
    r"|descărcare eșuată|installer|fisierul nu e un jar|PLUGINS-MISSING"
    # single-plugin bisect: the actual cause of a collapse is an exception or a
    # bot-kick, not the verdict line that merely reports it
    r"|Exception|BOTS-DIED|SERVER-REFUSED|Kicked|Disconnected"
    # the receipt already prints the bot-side cause ("  bot: kicked: ...") from
    # hold.jsonl's errors[] -- it was invisible because nothing matched it
    r"|  bot: |HOLD_ERR|steal: mediana|bot health:"
    # stall dumps: any dump section header (fixed-time or triggered) and the
    # frames that name a blocker
    r"|stall-[\w.-]+\.txt :: |waiting to lock|waiting on condition"
    # the frames under a dump header are the answer; the header alone is the question
    r"|^\s+at "
    # WHY an injection did not apply: Mixin prints the reason once, and it was
    # invisible (no keyword matched) while "compression=NOT APPLIED" showed.
    r"|mixin-err: |compress: |OxiAgent: |static_store: |tick: |TICK_AGENT |agent jar: |bandwidth: |InvalidInjection|Could not find @|mixin apply|org\.spongepowered\.asm\.mixin\.transformer"
)
ROW = re.compile(r"=== (\S+) ===")


def main() -> int:
    path = sys.argv[1] if len(sys.argv) > 1 else "srv/mf/RAPORT.txt"
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            rap = fh.read()
    except FileNotFoundError:
        print("::notice title=hold::RAPORT.txt missing")
        return 0
    emitted = 0
    for section in re.split(r"(?m)^(?==== \S+ ===)", rap):
        m = ROW.match(section)
        if not m:
            continue
        lines = section.splitlines()
        keys = [ln for ln in lines if KEYS.search(ln)]
        # death context: the lines right before a death key explain WHY the row
        # died -- "procesul a murit" alone is a verdict, not a cause.
        death = next((i for i, ln in enumerate(lines)
                      if "a murit" in ln or "a picat" in ln), None)
        if death is not None:
            ctx = [ln for ln in lines[max(0, death - 5):death + 1] if ln.strip()]
            keys = list(dict.fromkeys(ctx + keys))
        if not keys:
            # A section with no key lines is the finding, not an omission: the
            # row configured itself but never reached BOOT. Publishing its tail
            # is what turned "no row sections found" (a lie -- sections existed)
            # into the actual last words of the row.
            keys = [ln for ln in lines if ln.strip()][-8:]
            if not keys:
                continue
        # TWO ANNOTATIONS ON PURPOSE: the row's vital signs first, the stall
        # dump second. In one list the dump either floods the vitals or -- at
        # any cap below ~100 lines -- gets truncated away, which is how a
        # published dump once died inside its own notice.
        stall_re = re.compile(r"stall-|waiting to lock|eventloop|^\s+at ")
        stall = [ln for ln in keys if stall_re.search(ln)]
        vitals = [ln for ln in keys if not stall_re.search(ln)]
        body = "%0A".join(ln.replace("%", "%25").strip() for ln in vitals[:28])
        print(f"::notice title=hold {m.group(1)}::{body}")
        emitted += 1
        if stall and emitted < 10:
            body2 = "%0A".join(ln.replace("%", "%25").strip() for ln in stall[:40])
            print(f"::notice title=hold {m.group(1)} STALL::{body2}")
            emitted += 1
        if emitted >= 10:
            break
    if emitted == 0:
        print("::notice title=hold::no row sections found in RAPORT")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

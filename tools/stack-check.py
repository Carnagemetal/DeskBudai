#!/usr/bin/env python3
"""How much stack the bot's main task needs at its deepest, against how much there is. Run it after every firmware build:

    python3 tools/stack-check.py [deskbot-fw/target/xtensa-esp32s3-none-elf/release/deskbot-fw]

Needs xtensa-esp-elf's tools on PATH. Whatever static memory grows by, the stack loses, and nothing in the build says so:
0.10.0 was left with about 100 bytes and didn't start. It adds up the frames along the deepest path of calls it can see
(calls through pointers, panics and interrupts aren't in it), so it asks for room to spare as well.
"""
import re, struct, subprocess, sys

SPARE = 6 * 1024
elf = sys.argv[1] if len(sys.argv) > 1 else "deskbot-fw/target/xtensa-esp32s3-none-elf/release/deskbot-fw"
sys.setrecursionlimit(20000)


def tool(name, *a, text=None):
    return subprocess.run(["xtensa-esp-elf-" + name, *a], input=text, text=True, capture_output=True, check=True).stdout


data = open(elf, "rb").read()
loads = [tuple(int(x, 16) for x in m) for m in re.findall(r"LOAD\s+(\w+) (\w+) \w+ (\w+)", tool("readelf", "-lW", elf))]


def word(at):
    for off, addr, size in loads:
        if addr <= at <= addr + size - 4:
            return struct.unpack_from("<I", data, off + at - addr)[0]


frame, calls, name, regs, fn = {}, {}, {}, {}, None
for line in tool("objdump", "-d", elf).splitlines():
    if m := re.match(r"([0-9a-f]+) <(.*)>:", line):
        fn, regs = int(m[1], 16), {}
        name[fn], frame[fn], calls[fn] = m[2], 0, set()
    elif fn is None:
        continue
    elif m := re.search(r"\tentry\ta1, (\w+)", line):
        # (only as its first instruction: constants between functions can look like one)
        if int(line.split(":")[0], 16) == fn:
            frame[fn] = int(m[1], 0)
    elif m := re.search(r"\tl32r\t(a\d+), ([0-9a-f]+)", line):
        regs[m[1]] = word(int(m[2], 16))
    elif m := re.search(r"\tcallx\d+\t(a\d+)", line):
        calls[fn].add(regs.get(m[1]))
    elif m := re.search(r"\tcall\d+\t([0-9a-f]+)", line):
        calls[fn].add(int(m[1], 16))

known = {}


def deepest(a, above=frozenset()):
    if a in known:
        return known[a]
    if a not in frame or a in above or re.search(r"panic|unwrap_failed|expect_failed|slice_.*fail|alloc_error", name[a]):
        return 0, ()
    under = max((deepest(c, above | {a}) for c in calls[a]), default=(0, ()))
    known[a] = (frame[a] + under[0], (a,) + under[1])
    return known[a]


have = int(re.search(r"^\.stack\s+(\d+)", tool("size", "-A", elf), re.M)[1])
need, path = max(deepest(a) for a in name if "TaskStorage" in name[a] and "embassy_main_task" in name[a])
for a in path:
    print(f"{frame[a]:7}  {re.sub(r'\[[0-9a-f]{12,}\]', '', tool('c++filt', text=name[a]).strip())[:110]}")
print(f"stack: {have} bytes, {need} used at the deepest, {have - need} to spare")
if need < 10_000 or have - need < SPARE:
    sys.exit("too little to spare (or the main task wasn't found): move big buffers off the stack, or static data to PSRAM")

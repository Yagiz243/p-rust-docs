"""Checks that every Rust block of the tutorials exists in the tested apps of code/."""
import pathlib, re, sys, textwrap

root = pathlib.Path(__file__).parent.parent
flat = lambda text: "\n".join(line.strip() for line in text.splitlines() if line.strip())
bad = 0
for page, app in [("todo", "todo"), ("start", "counter")]:
    for lang in ("en", "fr"):
        text = (root / lang / f"{page}.md").read_text()
        for number, block in re.findall(r"^## (\d)|```rust\n(.*?)```", text, re.S | re.M):
            if number:
                step = min(int(number), 7)
                continue
            name = app if app == "counter" else f"{app}-{step}"
            code = flat((root / "code" / name / "src/lib.rs").read_text())
            # The tests are shown one at a time, so the last brace may differ.
            if flat(block) not in code and flat(block)[:-2] not in code:
                bad += 1
                print(f"{lang}/{page}.md: not in {name}:\n{textwrap.indent(block, '  ')}")
sys.exit(1 if bad else print("Every Rust block matches the tested code."))

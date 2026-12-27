"""Checks that every Rust block of the tutorials and component pages exists in the tested apps of code/."""
import pathlib, re, sys, textwrap

root = pathlib.Path(__file__).parent.parent
flat = lambda text: "\n".join(line.strip() for line in text.splitlines() if line.strip())
bad = seen = 0


def check(page, block, name, file="src/lib.rs"):
    global bad, seen
    seen += 1
    code = flat((root / "code" / name / file).read_text())
    # A test module can be shown in part, so its last brace may differ.
    if flat(block) not in code and flat(block)[:-2] not in code:
        bad += 1
        print(f"{page}: not in {name}:\n{textwrap.indent(block, '  ')}")


for lang in ("en", "fr"):
    for page, app, last in [("start", "counter", 0), ("todo", "todo", 7), ("shop", "shop", 7)]:
        text = (root / lang / f"{page}.md").read_text()
        step = 0
        for number, block in re.findall(r"^## (\d)|```rust\n(.*?)```", text, re.S | re.M):
            if number:
                step = min(int(number), last)
            elif "fn main" in block:
                check(f"{lang}/{page}.md", block, "shop-server", "src/main.rs")
            else:
                check(f"{lang}/{page}.md", block, f"{app}-{step}" if last else app)
    for file in sorted((root / lang / "components").glob("*.md")):
        for block in re.findall(r"```rust\n(.*?)```", file.read_text(), re.S):
            check(file.relative_to(root), block, "components")
print(f"{seen} Rust blocks checked, {bad} wrong.")
sys.exit(bool(bad))

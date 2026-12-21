"""Check local documentation links and prepare GitHub Wiki page links."""
from pathlib import Path
import re
import tomllib

root = Path(__file__).resolve().parents[1]
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
screenshots = f"https://raw.githubusercontent.com/tokyo-rights-service/nanshe/v{version}/site/"
dest = root / "builds/wiki"
dest.mkdir(parents=True, exist_ok=True)
pages = sorted((root / "wiki").glob("*.md"))
for path in [root / "README.md", *pages]:
    text = path.read_text(encoding="utf-8")
    for link in re.findall(r"\]\(([^)]+)\)", text):
        if "://" in link:
            continue
        if not (path.parent / link.partition("#")[0]).is_file():
            raise ValueError(f"Broken link in {path.name}: {link}")
    if path in pages:
        text = text.replace("](../site/", "](" + screenshots)
        text = re.sub(r"\[([^]]+)\]\(([\w-]+)\.md\)", r"[[\1|\2]]", text)
        (dest / path.name).write_text(text, encoding="utf-8")
print(f"Prepared {len(pages)} files in {dest}")

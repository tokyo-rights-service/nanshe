"""Assemble local site and GitHub Wiki archives. Nothing is uploaded."""
import argparse
import hashlib
from html.parser import HTMLParser
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tomllib
import zipfile

root = Path(__file__).resolve().parents[1]
dest = root / "builds"
site = root / "site"
pages = ["index.html", "en.html", "ko.html", "zh-CN.html"]
assets = [
    *pages, "nanshe.png", "style.css", "_headers", "demo.js", "samples.js",
    "orders.csv", "favicon.ico", "nanshe-source.zip",
    "register-en.png", "metrics-en.png",
    *(f"{view}-{lang}.png" for view in ["columns", "summary"] for lang in ["ja", "ko", "zh-CN", "en"]),
]


class Assets(HTMLParser):
    def __init__(self, directory):
        super().__init__()
        self.directory = directory

    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if key in ("src", "href") and not value.startswith(("#", "https://")):
                if not (self.directory / value).is_file():
                    raise ValueError(f"Missing local site file: {value}")


def bundle(path, directory, files):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
        for item in sorted(files):
            if item in pages:
                Assets(directory).feed((directory / item).read_text(encoding="utf-8"))
            archive.write(directory / item, item)
    with zipfile.ZipFile(path) as archive:
        if archive.testzip() is not None:
            raise ValueError(f"Invalid ZIP: {path}")
    print(path)


def checksum(path):
    return f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"


def windows():
    version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
    out = dest / version
    candidate = out / "site"
    candidate.mkdir(parents=True, exist_ok=True)
    installers = []
    for arch in ["x64", "arm64"]:
        exe = out / f"nanshe-{version}-windows-{arch}-setup.exe"
        digest = exe.with_suffix(".exe.sha256")
        if digest.read_text() != checksum(exe):
            raise ValueError(f"Installer checksum mismatch: {exe}")
        installers.extend([exe.name, digest.name])
    files = [out / name for name in installers if name.endswith(".exe")]
    (out / "SHA256SUMS").write_text("".join(map(checksum, files)), encoding="utf-8")
    installers.append("SHA256SUMS")
    for item in installers:
        shutil.copyfile(out / item, candidate / item)
    for item in assets:
        if item not in pages:
            shutil.copyfile(site / item, candidate / item)
    runpy.run_path(str(root / "tools/site.py"))["build_pages"](candidate, offline=True)
    prefix = f"nanshe-{version}"
    bundle(out / f"{prefix}-site.zip", candidate, assets + installers)
    for name, source in [("source.zip", site / "nanshe-source.zip"),
                         ("wiki.zip", dest / "nanshe-wiki.zip"),
                         ("notes.md", root / "RELEASE.md")]:
        shutil.copyfile(source, out / f"{prefix}-{name}")


parser = argparse.ArgumentParser()
parser.add_argument("--windows", action="store_true", help="Stage the local installers and download pages")
args = parser.parse_args()
for script in ["wiki.py", "site.py"]:
    subprocess.run([sys.executable, root / "tools" / script], check=True)
bundle(dest / "nanshe-site.zip", site, assets)
bundle(dest / "nanshe-wiki.zip", dest / "wiki", [p.name for p in (root / "wiki").glob("*.md")])
if args.windows:
    windows()

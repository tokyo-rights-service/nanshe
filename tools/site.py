"""Build the static pages, synthetic demo data and downloadable source archive."""
from pathlib import Path
import csv
import itertools
import json
import shutil
import tomllib
import zipfile

root = Path(__file__).resolve().parents[1]
site = root / "site"
repo = "https://github.com/tokyo-rights-service/nanshe"
domain = "https://nanshe.rights.tokyo"
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
languages = {"ja": "日本語", "en": "English", "ko": "한국어", "zh-CN": "简体中文"}
copy = {
    "ja": [
        "表をまとめて、", "ファイルを軽く。",
        "CSV・TSV を複数の列でグループ化。必要な数字や文字だけを集計して、新しいファイルに保存します。",
        "サンプルで試す", "入手方法", "データは端末内で処理します。元ファイルはそのままです。",
        "108 行を何行にする？", "お店の注文データで試してみましょう。店舗と商品でまとめると、9 行で販売数と売上がわかります。チェックを外すと、さらに少ない行にまとまります。",
        "グループキーを選ぶ", "店舗", "商品", "販売経路", "行", "元の CSV", "結果の CSV",
        "集計から保存まで", "ファイルを開く", "ファイルかフォルダをドロップ。左の一覧から CSV・TSV を開き、文字コードと先頭行を確認します。",
        "キーと集計方法を選ぶ", "列を選んだ順にグループ化。合計、中央値、ユニーク件数、文字列連結など 24 種類から複数指定できます。",
        "サイズを比べて保存", "「集計する」で全行を処理。行数とバイト数を確認してから「新規ファイルに保存」を選びます。",
        "ソースコードを入手", "ZIP を展開し、Rust とビルドツールを用意して実行します。詳細は同梱の README と英語版 Wiki をご覧ください。",
        "コードは MIT ライセンスです。イラスト・ロゴは対象外です。", "先頭に戻る"
    ],
    "en": [
        "Group the rows.", "Shrink the file.",
        "Group CSV and TSV rows by multiple columns. Keep the figures and text you need in a new file.",
        "Try the sample", "Get nanshe", "Local processing keeps your original file intact.",
        "How small can 108 rows get?", "Group orders by store and product to see units and revenue in nine rows. Clear a key to combine more orders.",
        "Group by", "Store", "Product", "Channel", "rows", "Original CSV", "Summary CSV",
        "From orders to totals", "Open a file", "Drop a file or folder. Open a CSV or TSV from Folders and check the encoding and first row.",
        "Choose keys and metrics", "Pick columns in order. Combine any of 24 operations, including sum, median, distinct count and text joins.",
        "Compare and save", "Select Aggregate to process every row. Compare rows and bytes, then choose Save new file.",
        "Download source", "Extract the ZIP and run these commands with Rust and native build tools. The README and English Wiki are included.",
        "MIT-licensed code. Artwork and logos are excluded.", "Back to top"
    ],
    "zh-CN": [
        "汇总表格，", "精简文件。",
        "按多列对 CSV 和 TSV 进行分组，只将所需的统计数字和文本保存到新文件中。",
        "试用示例数据", "获取 nanshe", "数据在本地处理，源文件保持不变。",
        "108 行能精简到几行？", "按门店和商品汇总订单，只需 9 行即可查看销售数量与销售额。取消选择一列即可进一步合并。",
        "选择分组列", "门店", "商品", "渠道", "行", "原始 CSV", "汇总 CSV",
        "从订单到汇总表", "打开文件", "拖入文件或文件夹。从左侧列表打开 CSV 或 TSV，确认编码和首行设置。",
        "选择分组列和统计方式", "按照选择顺序分组。可组合使用求和、中位数、去重计数、文本拼接等 24 种统计方式。",
        "比较大小并保存", "点击“开始汇总”处理全部数据。比较行数和字节数后，选择“另存为新文件”。",
        "下载源代码", "解压 ZIP，准备 Rust 和本地构建工具，然后运行以下命令。详见随附的 README 和英文 Wiki。",
        "代码采用 MIT 许可证。插画和标志除外。", "返回顶部"
    ],
    "ko": [
        "표를 요약하고", "파일을 가볍게.",
        "CSV와 TSV를 여러 열로 그룹화하세요. 필요한 수치와 텍스트만 집계하여 새 파일로 저장합니다.",
        "예제로 체험하기", "nanshe 받기", "기기에서 처리하며 원본 파일은 그대로 유지됩니다.",
        "108행을 얼마나 줄일 수 있을까요?", "주문을 매장과 상품별로 묶으면 9행으로 판매량과 매출을 확인할 수 있습니다. 키를 해제하면 더 많은 주문이 한 행에 묶입니다.",
        "그룹 키 선택", "매장", "상품", "판매 경로", "행", "원본 CSV", "결과 CSV",
        "주문에서 합계까지", "파일 열기", "파일이나 폴더를 끌어놓으세요. 왼쪽 목록에서 CSV 또는 TSV를 열고 인코딩과 첫 행을 확인하세요.",
        "키와 집계 방식 선택", "열을 선택한 순서로 그룹화합니다. 합계, 중앙값, 고유 값 수, 문자열 연결 등 24가지 방식을 조합하세요.",
        "크기를 비교하고 저장", "집계 실행을 눌러 모든 행을 처리합니다. 행 수와 바이트 수를 비교하고 새 파일로 저장을 선택하세요.",
        "소스 코드 받기", "ZIP을 풀고 Rust와 빌드 도구를 준비한 후 아래 명령을 실행하세요. 동봉된 README와 영어 Wiki를 참고하세요.",
        "코드는 MIT 라이선스입니다. 그림과 로고는 제외됩니다.", "맨 위로"
    ]
}

def page(lang):
    return ("index" if lang == "ja" else lang) + ".html"


warnings = {
    "ja": "Windows 用の未署名テスト版です。実機検証前のため、機密情報を含まないデータのコピーでお試しください。Mac 版は準備中です。",
    "en": "Unsigned Windows test builds. Native device testing is pending. Try copies of non-sensitive files. The Mac build is in preparation.",
    "ko": "서명되지 않은 Windows 테스트 버전입니다. 실기기 검증 전이므로 민감한 정보가 없는 파일 복사본을 사용하세요. Mac 버전은 준비 중입니다.",
    "zh-CN": "Windows 测试版未经签名，尚待真机验证。请使用不含敏感信息的文件副本。Mac 版正在准备中。"
}


def build_pages(directory=site, offline=False):
    prefix = "" if offline else f"{repo}/releases/download/v{version}/"
    source = "nanshe-source.zip" if offline else f"{repo}/archive/refs/tags/v{version}.zip"
    urls = {code: f"{domain}/" + ("" if code == "ja" else code) for code in languages}
    alternates = "\n".join(f'<link rel="alternate" hreflang="{code}" href="{url}">'
                           for code, url in urls.items())
    downloads = ""
    for arch in ["x64", "arm64"]:
        name = f"{prefix}nanshe-{version}-windows-{arch}-setup.exe"
        downloads += (f'<div class="links"><a download href="{name}">↓ Windows {arch if arch == "x64" else "ARM64"}</a>'
                      f'<a download href="{name}.sha256">SHA-256</a></div>')
    for lang, t in copy.items():
        nav = ""
        for code, label in languages.items():
            current = ' aria-current="page"' if lang == code else ""
            nav += f'<a href="{page(code)}" lang="{code}" hreflang="{code}"{current}>{label}</a>'
        keys = "".join(f'<label><input type="checkbox" value="{key}" {"checked" if i < 2 else ""}> {t[9+i]}</label>'
                       for i, key in enumerate(["store","product","channel"]))
        steps = "".join(f'<li><strong>{t[i]}</strong><p>{t[i+1]}</p></li>' for i in [16,18,20])
        html = f"""<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>nanshe — {t[0]} {t[1]}</title>
<meta name="description" content="{t[2]}">
<link rel="canonical" href="{urls[lang]}">
{alternates}
<link rel="icon" href="favicon.ico">
<link rel="stylesheet" href="style.css">
<script src="samples.js" defer></script>
<script src="demo.js" defer></script>
</head>
<body id="top">
<header class="wrap">
<a href="#top" aria-label="nanshe" class="mark"><span class="art badge"></span><span class="art word"></span></a>
<nav aria-label="Language">{nav}</nav>
</header>
<main>
<section class="wrap hero">
<div><div class="kicker">CSV &amp; TSV · DESKTOP</div>
<h1>{t[0]}<br><em>{t[1]}</em></h1>
<p>{t[2]}</p>
<div class="actions"><a href="#demo">{t[3]}　↓</a><a href="#get">{t[4]}</a></div>
<small>{t[5]}</small></div>
<div class="art mascot" role="img" aria-label="nanshe"></div>
</section>
<section class="dark" id="demo"><div class="wrap example">
<div><div class="kicker">ORDERS.CSV</div><h2>{t[6]}</h2><p>{t[7]}</p>
<fieldset><legend>{t[8]}</legend>{keys}</fieldset>
<div class="links"><a download href="orders.csv">↓ {t[13]}</a>
<a id="result" download="orders_summary.csv">↓ {t[14]}</a></div></div>
<div class="paper">
<div class="stats" aria-live="polite"><div><strong>108 → <span id="rows">9</span> {t[12]}</strong>
<br>2,804 B → <span id="bytes">215</span> B</div><b id="percent">-92.3%</b></div>
<div class="scroll" tabindex="0"><table aria-label="{t[14]}"><thead></thead><tbody></tbody></table></div></div>
</div></section>
<section class="wrap guide" id="guide">
<a href="summary-{lang}.png"><img src="summary-{lang}.png" width="1220" height="780" alt="nanshe · {t[15]}" loading="lazy"></a>
<div><div class="kicker">NANSHE · 01 — 03</div><h2>{t[15]}</h2><ol>{steps}</ol></div>
</section>
<section class="wrap install" id="get"><div><div class="kicker">OPEN SOURCE · RUST</div><h2>nanshe {version}</h2><p>{warnings[lang]}</p>{downloads}
<div class="links"><a href="{repo}/releases/tag/v{version}">GitHub Releases</a><a href="{prefix}SHA256SUMS">SHA256SUMS</a></div></div>
<div><a class="button" download href="{source}">↓ {t[22]} (ZIP)</a>
<pre><code>cargo test --locked
cargo run --locked --release</code></pre><small>{t[23]}</small>
<div class="links"><a href="{repo}">GitHub</a><a href="{repo}/blob/main/wiki/Home.md">Wiki</a></div></div>
</section>
</main>
<footer class="wrap"><small>nanshe · {t[24]}</small><a href="#top">{t[25]} ↑</a></footer>
</body>
</html>
"""
        (directory / page(lang)).write_text(html, encoding="utf-8")


def demo():
    orders = root / "examples/orders.csv"
    shutil.copyfile(orders, site / "orders.csv")
    data = {}
    with orders.open(encoding="utf-8") as f:
        items = list(csv.DictReader(f))
    for n in range(4):
        for cols in itertools.combinations(["store", "product", "channel"], n):
            groups = {}
            for item in items:
                k = tuple(item[c] for c in cols)
                row = groups.setdefault(k, [0, 0, 0])
                row[0] += int(item["units"])
                row[1] += int(item["revenue"].split(".")[0])
                row[2] += 1
            csv_text = ",".join([*cols, "units_sum", "revenue_sum", "rows"]) + "\n"
            for key, totals in sorted(groups.items()):
                csv_text += ",".join([*key, *map(str, totals)]) + "\n"
            data[",".join(cols)] = csv_text
    assert orders.stat().st_size == 2804 and len(data["store,product"]) == 215
    (site / "samples.js").write_text(f"const inputSize = {orders.stat().st_size};\nconst samples = {json.dumps(data)};\n")


def bundle():
    with zipfile.ZipFile(site / "nanshe-source.zip","w",zipfile.ZIP_DEFLATED) as archive:
        for pattern in ["Cargo.*", "*.rs", "*.md", "LICENSE", "assets/*.png", "examples/*", "src/*.rs",
                        "wiki/*.md", "packaging/*", "packaging/licenses/*.txt", "tools/*.py",
                        "site/*.png", "site/*.js", "site/*.css", "site/*.html", "site/*.ico",
                        "site/*.csv", "site/_headers", ".gitattributes", ".gitignore", ".github/workflows/*.yml"]:
            for path in sorted(root.glob(pattern)):
                if path.is_file():
                    archive.write(path, "nanshe/" + str(path.relative_to(root)))


if __name__ == "__main__":
    shutil.copyfile(root / "assets/nanshe.png", site / "nanshe.png")
    demo()
    build_pages()
    bundle()

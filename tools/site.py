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
        "CSV・TSV・TXT を複数の列でグループ化し、必要な数字や文字を新しいファイルにまとめます。集計方法を登録して、翌月のファイルにも使えます。",
        "サンプルで試す", "入手方法", "データは端末内で処理します。元ファイルはそのままです。",
        "108 行を何行にする？", "お店の注文データで試してみましょう。店舗と商品でまとめると、9 行で販売数と売上がわかります。チェックを外すと、さらに少ない行にまとまります。",
        "グループキーを選ぶ", "店舗", "商品", "販売経路", "行", "元の CSV", "結果の CSV",
        "列ごとに集計を設定", "ファイルを開く", "ファイルやフォルダをドロップ。拡張子のない表は「ファイル」メニューからすべてのファイルを対象に選べます。",
        "先頭の値を見て選ぶ", "列名や列番号の横にある値を確認し、グループキーか集計方法を指定します。合計、中央値、連結など 24 種類の集計に対応しています。",
        "パターンを登録", "キーや集計方法、出力列名を保存。同じ列名がそろったファイルには、再起動後も設定を自動で適用できます。",
        "ソースコードを入手", "ZIP を展開し、Rust とビルドツールを用意して実行します。詳細は同梱の README と英語版 Wiki をご覧ください。",
        "コードは MIT ライセンスです。イラスト・ロゴは対象外です。", "先頭に戻る",
        "集計前後を見比べる",
        "「集計する」を押すと、元データが上に、集計結果が下に並びます。境界をドラッグして高さを調整できます。",
        "行数とバイト数は 3 桁区切りで表示します。各表のプレビューは先頭 200 行まで。「新規ファイルに保存」で集計結果の全行を UTF-8 の CSV・TSV に書き出します。",
        "パターンの照合条件を見る（英語）"
    ],
    "en": [
        "Group the rows.", "Shrink the file.",
        "Summarize CSV, TSV and TXT files by multiple columns. Save the figures and text you need in a new file and reuse the settings next month.",
        "Try the sample", "Get nanshe", "Local processing keeps your original file intact.",
        "How small can 108 rows get?", "Group orders by store and product to see units and revenue in nine rows. Clear a key to combine more orders.",
        "Group by", "Store", "Product", "Channel", "rows", "Original CSV", "Summary CSV",
        "Set up each column", "Open a table", "Drop a file or folder. For exports without an extension, choose File → Open from all files.",
        "Check the sample values", "Choose a key or metrics beside each column name or number. Combine 24 operations, including sums, medians and text joins.",
        "Register a pattern", "Save keys, metrics and output names. Reopen nanshe and the settings can apply automatically to files with matching columns.",
        "Download source", "Extract the ZIP and run these commands with Rust and native build tools. The README and English Wiki are included.",
        "MIT-licensed code. Artwork and logos are excluded.", "Back to top",
        "Compare the two tables",
        "Choose Aggregate to see the original above the summary. Drag the divider to give either table more room.",
        "Row counts and byte sizes use thousands separators. Each preview shows up to 200 records. Choose Save new file to export the entire summary as UTF-8 CSV or TSV.",
        "See how patterns match"
    ],
    "zh-CN": [
        "汇总表格，", "精简文件。",
        "按多列汇总 CSV、TSV 和 TXT 文件，将所需的数字和文本保存到新文件中。保存设置后，下个月可以继续使用。",
        "试用示例数据", "获取 nanshe", "数据在本地处理，源文件保持不变。",
        "108 行能精简到几行？", "按门店和商品汇总订单，只需 9 行即可查看销售数量与销售额。取消选择一列即可进一步合并。",
        "选择分组列", "门店", "商品", "渠道", "行", "原始 CSV", "汇总 CSV",
        "逐列设置汇总方式", "打开表格", "拖入文件或文件夹。对于没有扩展名的文件，可在“文件”菜单中选择从所有文件中打开。",
        "查看示例值", "在列名或列号旁查看前几条数据，为每列指定分组列或统计方式。支持求和、中位数、拼接等 24 种统计方式。",
        "注册模式", "保存分组列、统计方式和输出列名。重新启动应用后，仍能对列名匹配的文件自动应用设置。",
        "下载源代码", "解压 ZIP，准备 Rust 和本地构建工具，然后运行以下命令。详见随附的 README 和英文 Wiki。",
        "代码采用 MIT 许可证。插画和标志除外。", "返回顶部",
        "对比汇总前后的数据",
        "点击“开始汇总”，上方显示源数据，下方显示汇总结果。拖动分隔线即可调整两个区域的高度。",
        "行数和字节数采用千位分隔符。每张表最多预览前 200 行。选择“另存为新文件”即可将全部汇总结果导出为 UTF-8 编码的 CSV 或 TSV。",
        "了解模式的匹配规则（英文）"
    ],
    "ko": [
        "표를 요약하고", "파일을 가볍게.",
        "CSV, TSV, TXT 파일을 여러 열로 그룹화하세요. 필요한 수치와 텍스트를 새 파일에 저장하고 다음 달에도 같은 설정을 사용할 수 있습니다.",
        "예제로 체험하기", "nanshe 받기", "기기에서 처리하며 원본 파일은 그대로 유지됩니다.",
        "108행을 얼마나 줄일 수 있을까요?", "주문을 매장과 상품별로 묶으면 9행으로 판매량과 매출을 확인할 수 있습니다. 키를 해제하면 더 많은 주문이 한 행에 묶입니다.",
        "그룹 키 선택", "매장", "상품", "판매 경로", "행", "원본 CSV", "결과 CSV",
        "열별 집계 설정", "표 열기", "파일이나 폴더를 끌어놓으세요. 확장자가 없는 파일은 파일 메뉴에서 모든 파일을 대상으로 선택할 수 있습니다.",
        "예시 값 확인", "열 이름이나 번호 옆의 값을 보고 그룹 키 또는 집계 방식을 선택하세요. 합계, 중앙값, 문자열 연결 등 24가지 방식을 지원합니다.",
        "패턴 등록", "키, 집계 방식, 출력 열 이름을 저장하세요. 앱을 다시 실행해도 열 이름이 일치하는 파일에 설정을 자동으로 적용할 수 있습니다.",
        "소스 코드 받기", "ZIP을 풀고 Rust와 빌드 도구를 준비한 후 아래 명령을 실행하세요. 동봉된 README와 영어 Wiki를 참고하세요.",
        "코드는 MIT 라이선스입니다. 그림과 로고는 제외됩니다.", "맨 위로",
        "집계 전후 비교",
        "집계 실행을 누르면 원본이 위에, 집계 결과가 아래에 표시됩니다. 경계선을 끌어 각 영역의 높이를 조절하세요.",
        "행 수와 바이트 수는 세 자리마다 쉼표로 구분합니다. 각 표에서 처음 200행까지 미리 볼 수 있습니다. 새 파일로 저장을 누르면 전체 결과를 UTF-8 CSV 또는 TSV로 내보냅니다.",
        "패턴 일치 규칙 보기(영어)"
    ]
}

def page(lang):
    return ("index" if lang == "ja" else lang) + ".html"


windows_release = "0.1.0-preview.3"
mac_release = f"v{version}"
mac_image = f"{repo}/releases/download/{mac_release}/nanshe-{version}-macos-arm64.dmg"
mac_notes = {
    "ja": "Apple シリコン搭載 Mac 専用です。署名・Apple 公証済みの DMG を開き、nanshe を「アプリケーション」にドラッグしてください。",
    "en": "For Apple silicon Macs only. Open the signed and Apple-notarized DMG and drag nanshe to Applications.",
    "ko": "Apple Silicon Mac 전용입니다. 서명 및 Apple 공증을 마친 DMG를 열고 nanshe를 응용 프로그램 폴더로 드래그하세요.",
    "zh-CN": "仅适用于搭载 Apple 芯片的 Mac。打开已签名并通过 Apple 公证的 DMG，将 nanshe 拖到“应用程序”文件夹。",
}

warnings = {
    "ja": "Windows 用の未署名テスト版です。実機検証前のため、機密情報を含まないデータのコピーでお試しください。",
    "en": "Unsigned Windows test builds. Native device testing is pending. Try copies of non-sensitive files.",
    "ko": "서명되지 않은 Windows 테스트 버전입니다. 실기기 검증 전이므로 민감한 정보가 없는 파일 복사본을 사용하세요.",
    "zh-CN": "Windows 测试版未经签名，尚待真机验证。请使用不含敏感信息的文件副本。"
}


def build_pages(directory=site, offline=False):
    windows_version = version if offline else windows_release
    prefix = "" if offline else f"{repo}/releases/download/v{windows_version}/"
    source = "nanshe-source.zip" if offline else f"{repo}/archive/refs/tags/v{version}.zip"
    urls = {code: f"{domain}/" + ("" if code == "ja" else code) for code in languages}
    alternates = "\n".join(f'<link rel="alternate" hreflang="{code}" href="{url}">'
                           for code, url in urls.items())
    downloads = ""
    for arch in ["x64", "arm64"]:
        name = f"{prefix}nanshe-{windows_version}-windows-{arch}-setup.exe"
        downloads += (f'<div class="links"><a download href="{name}">↓ Windows {arch if arch == "x64" else "ARM64"}</a>'
                      f'<a download href="{name}.sha256">SHA-256</a></div>')
    for lang, t in copy.items():
        mac = "" if offline else (
            f'<p>{mac_notes[lang]}</p><div class="links">'
            f'<a download href="{mac_image}">↓ macOS (Apple Silicon) {version}</a>'
            f'<a download href="{mac_image}.sha256">SHA-256</a>'
            f'<a href="{repo}/releases/tag/{mac_release}">GitHub Releases</a></div>'
        )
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
<div><div class="kicker">CSV · TSV · TXT</div>
<h1>{t[0]}<br><em>{t[1]}</em></h1>
<p>{t[2]}</p>
<div class="actions"><a href="#demo">{t[3]}　↓</a><a href="#get">{t[4]}</a></div>
<small>{t[5]}</small></div>
<svg class="mascot" viewBox="46 8 740 1007" role="img" aria-label="nanshe">
  <defs>
    <filter id="paper-alpha" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
      <feColorMatrix values="1 0 0 0 0
                             0 1 0 0 0
                             0 0 1 0 0
                             0 0 -20 17.8 0"/>
    </filter>
  </defs>
  <image href="nanshe.png" width="1254" height="1254"/>
</svg>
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
<a href="columns-{lang}.png"><img src="columns-{lang}.png" width="1220" height="780" alt="nanshe · {t[15]}" loading="lazy"></a>
<div><div class="kicker">COLUMNS</div><h2>{t[15]}</h2><ol>{steps}</ol>
<a class="guide-link" href="{repo}/wiki/Patterns">{t[29]} →</a></div>
</section>
<section class="wrap guide comparison">
<div><div class="kicker">BEFORE / AFTER</div><h2>{t[26]}</h2><p>{t[27]}</p><p>{t[28]}</p></div>
<a href="summary-{lang}.png"><img src="summary-{lang}.png" width="1220" height="780" alt="nanshe · {t[26]}" loading="lazy"></a>
</section>
<section class="wrap install" id="get"><div><div class="kicker">OPEN SOURCE · RUST</div><h2>nanshe</h2>{mac}<p>{warnings[lang]}</p>{downloads}
<div class="links"><a href="{repo}/releases/tag/v{windows_version}">Windows {windows_version} · GitHub Releases</a><a href="{prefix}SHA256SUMS">SHA256SUMS</a></div></div>
<div><a class="button" download href="{source}">↓ {t[22]} (ZIP)</a>
<pre><code>cargo test --locked
cargo run --locked --release</code></pre><small>{t[23]}</small>
<div class="links"><a href="{repo}">GitHub</a><a href="{repo}/wiki">Wiki</a></div></div>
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

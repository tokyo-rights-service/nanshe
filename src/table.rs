use crate::aggregate::{Metric, Op, State};
use anyhow::{Context, Result, ensure};
use csv::{ByteRecord, ReaderBuilder, WriterBuilder};
use encoding_rs::{Encoding, UTF_8};
use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
use tempfile::NamedTempFile;

pub const LIMIT: usize = 200;
pub type Row = Vec<String>;
pub const INPUT_EXTENSIONS: [&str; 3] = ["csv", "tsv", "txt"];

pub fn folder_candidate(path: &Path) -> bool {
    path.extension().is_none_or(|ext| {
        INPUT_EXTENSIONS
            .iter()
            .any(|name| ext.eq_ignore_ascii_case(name))
    })
}

fn unsupported_file() -> &'static str {
    tr!(
        "このファイルは開けません。カンマまたはタブ区切りのテキストを選択してください。",
        "Cannot open this file. Choose comma- or tab-separated text.",
        "无法打开此文件。请选择以逗号或制表符分隔的文本。",
        "이 파일을 열 수 없습니다. 쉼표나 탭으로 구분된 텍스트를 선택하세요."
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Csv,
    Tsv,
}
impl Format {
    pub fn detect(path: &Path) -> Result<Self> {
        // Check before opening so a dropped pipe or device cannot block the UI.
        ensure!(path.metadata()?.is_file(), unsupported_file());
        let mut sample = Vec::new();
        File::open(path)?.take(64 * 1024).read_to_end(&mut sample)?;
        ensure!(
            !sample.starts_with(b"%PDF-")
                && !sample.iter().any(|b| matches!(b, 0..=8 | 11 | 14..=31)),
            unsupported_file()
        );
        let ext = path.extension().unwrap_or_default();
        if ext.eq_ignore_ascii_case("csv") {
            return Ok(Self::Csv);
        }
        if ext.eq_ignore_ascii_case("tsv") {
            return Ok(Self::Tsv);
        }

        // Inspect the first non-empty logical record before decoding. A pair
        // of escaped quotes toggles twice, leaving the quoted state intact.
        let mut quoted = false;
        let mut comma = false;
        let mut started = false;
        for &b in sample.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&sample) {
            match b {
                b'"' => quoted = !quoted,
                b'\t' if !quoted => return Ok(Self::Tsv),
                b',' if !quoted => comma = true,
                b'\r' | b'\n' if !quoted && !started => continue,
                b'\r' | b'\n' if !quoted => break,
                _ => {}
            }
            started = true;
        }
        if comma {
            return Ok(Self::Csv);
        }
        // Keep single-column TXT inputs usable. Unfamiliar names need
        // evidence of a table before creating a tab.
        ensure!(ext.eq_ignore_ascii_case("txt"), unsupported_file());
        Ok(Self::Tsv)
    }
    pub fn ext(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Tsv => "tsv",
        }
    }
    pub fn delimiter(self) -> u8 {
        match self {
            Self::Csv => b',',
            Self::Tsv => b'\t',
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Import {
    pub format: Format,
    pub header: bool,
    pub encoding: &'static Encoding,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub keys: Vec<usize>,
    pub metrics: Vec<Metric>,
    pub output: Format,
}
impl Plan {
    pub fn has_metric(&self, col: usize) -> bool {
        self.metrics
            .iter()
            .any(|m| m.col == col && m.op != Op::Rows)
    }
    pub fn is_empty(&self) -> bool {
        self.metrics.is_empty() && self.keys.is_empty()
    }
    pub fn headers(&self, source: &[String]) -> Result<Row> {
        ensure!(
            !self.is_empty(),
            tr!(
                "キーか集計を追加してください",
                "Add a key or metric",
                "请添加分组列或统计项",
                "키 또는 집계를 추가하세요"
            )
        );
        ensure!(
            self.keys
                .iter()
                .all(|i| *i < source.len() && !self.has_metric(*i))
                && self
                    .metrics
                    .iter()
                    .all(|m| m.col < source.len() && m.percentile <= 100),
            tr!(
                "列の設定が無効です",
                "Invalid columns",
                "列设置无效",
                "잘못된 열 설정"
            )
        );
        let cols: Row = self
            .keys
            .iter()
            .map(|&i| source[i].clone())
            .chain(self.metrics.iter().map(|m| m.name(source)))
            .collect();
        let mut names = HashSet::new();
        for name in &cols {
            ensure!(
                names.insert(name),
                "{} · {name}",
                tr!(
                    "出力列名が重複しています",
                    "Duplicate output name",
                    "输出列名重复",
                    "중복된 출력 이름"
                )
            );
        }
        Ok(cols)
    }
}

#[derive(serde::Serialize)]
pub struct Preview {
    pub headers: Row,
    pub rows: Vec<Row>,
}
pub struct Source {
    pub path: PathBuf,
    pub options: Import,
    // Preserve the original layout only when blank or repeated names were normalized.
    pub original_headers: Option<Row>,
    pub preview: Preview,
    pub bytes: u64,
    modified: Option<std::time::SystemTime>,
}
pub struct Report {
    pub preview: Preview,
    pub count: u64,
    pub groups: usize,
    pub bytes: u64,
    file: NamedTempFile,
}

#[derive(Default)]
pub struct Progress {
    pub rows: AtomicU64,
    pub cancel: AtomicBool,
}
impl Progress {
    fn check(&self) -> Result<()> {
        ensure!(
            !self.cancel.load(Ordering::Relaxed),
            tr!("キャンセルしました", "Cancelled", "已取消", "취소됨")
        );
        Ok(())
    }
}

// The csv parser accepts unfinished quotes. Validate while reading so a broken
// quoted field cannot silently swallow the remaining records.
struct Checked {
    file: File,
    delimiter: u8,
    state: Quote,
    line: u64,
}
#[derive(Clone, Copy)]
enum Quote {
    Start,
    Plain,
    Quoted,
    Closed,
}
impl Read for Checked {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        use Quote::*;
        let n = self.file.read(buf)?;
        let invalid = |line| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{} {line}",
                    tr!(
                        "引用符が不正です。行",
                        "Invalid quoting at line",
                        "引号格式错误，行",
                        "잘못된 따옴표, 줄"
                    )
                ),
            )
        };
        if n == 0 && matches!(self.state, Quoted) {
            return Err(invalid(self.line));
        }
        for &b in &buf[..n] {
            if b == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    unsupported_file(),
                ));
            }
            self.state = match (self.state, b) {
                (Quoted, b'"') => Closed,
                (Quoted, _) => Quoted,
                (Start | Closed, b'"') => Quoted,
                (_, b'\r' | b'\n') => Start,
                _ if b == self.delimiter => Start,
                (Closed, _) | (Plain, b'"') => return Err(invalid(self.line)),
                _ => Plain,
            };
            if b == b'\n' {
                self.line += 1
            }
        }
        Ok(n)
    }
}

struct Input {
    reader: csv::Reader<Checked>,
    record: ByteRecord,
    pending: Option<Row>,
    options: Import,
}
impl Input {
    fn open(path: &Path, options: Import) -> Result<(Self, Row, Option<Row>)> {
        use std::io::Seek;
        let mut file = File::open(path)?;
        ensure!(
            file.metadata()?.is_file(),
            tr!(
                "通常のファイルを選択してください",
                "Choose a regular file",
                "请选择普通文件",
                "일반 파일을 선택하세요"
            )
        );
        let mut bom = [0; 3];
        if file.read(&mut bom)? != 3 || bom != [239, 187, 191] {
            file.rewind()?
        } else {
            ensure!(
                options.encoding == UTF_8,
                tr!(
                    "UTF-8 を選択してください",
                    "Select UTF-8",
                    "请选择 UTF-8",
                    "UTF-8을 선택하세요"
                )
            )
        }
        let delimiter = options.format.delimiter();
        let reader = ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(false)
            .from_reader(Checked {
                file,
                delimiter,
                state: Quote::Start,
                line: 1,
            });
        let mut input = Self {
            reader,
            record: ByteRecord::new(),
            pending: None,
            options,
        };
        let mut headers =
            input
                .next()?
                .context(tr!("空のファイルです", "Empty file", "空文件", "빈 파일"))?;
        if !options.header {
            let width = headers.len();
            input.pending = Some(headers);
            headers = vec![String::new(); width];
        }
        let original = options.header.then(|| headers.clone());
        let mut used = HashSet::new();
        for (i, name) in headers.iter_mut().enumerate() {
            if name.trim().is_empty() {
                *name = format!("C{}", i + 1)
            }
            let base = name.clone();
            let mut k = 2;
            while !used.insert(name.clone()) {
                *name = format!("{base}_{k}");
                k += 1
            }
        }
        let original = original.filter(|raw| raw != &headers);
        Ok((input, headers, original))
    }
    fn next(&mut self) -> Result<Option<Row>> {
        if self.pending.is_some() {
            return Ok(self.pending.take());
        }
        if !self.reader.read_byte_record(&mut self.record).context(tr!(
            "区切り・列数・引用符を確認してください",
            "Check delimiter, column count and quotes",
            "请检查分隔符、列数和引号",
            "구분 기호, 열 수 및 따옴표를 확인하세요"
        ))? {
            return Ok(None);
        }
        let mut row = Vec::with_capacity(self.record.len());
        for field in &self.record {
            let value = self
                .options
                .encoding
                .decode_without_bom_handling_and_without_replacement(field)
                .with_context(|| {
                    format!(
                        "{} {}",
                        tr!(
                            "文字コードを確認してください。行",
                            "Check encoding at line",
                            "请检查编码，行",
                            "인코딩 확인, 줄"
                        ),
                        self.record.position().unwrap().line()
                    )
                })?;
            row.push(value.into_owned());
        }
        Ok(Some(row))
    }
}

impl Source {
    pub fn open(path: PathBuf, options: Import) -> Result<Self> {
        let stat = path.metadata()?;
        let (mut input, headers, original_headers) = Input::open(&path, options)?;
        let mut rows = vec![];
        while rows.len() < LIMIT
            && let Some(row) = input.next()?
        {
            rows.push(row)
        }
        Ok(Self {
            path,
            options,
            original_headers,
            preview: Preview { headers, rows },
            bytes: stat.len(),
            modified: stat.modified().ok(),
        })
    }
    fn unchanged(&self) -> Result<()> {
        let stat = self.path.metadata()?;
        ensure!(
            stat.len() == self.bytes && stat.modified().ok() == self.modified,
            tr!(
                "元ファイルが変更されました。再読込してください",
                "File changed. Reload it.",
                "文件已更改，请重新加载",
                "파일이 변경되었습니다. 다시 여세요"
            )
        );
        Ok(())
    }
    pub fn run(&self, plan: &Plan, progress: &Progress) -> Result<Report> {
        self.unchanged()?;
        let (mut input, names, original_headers) = Input::open(&self.path, self.options)?;
        ensure!(
            names == self.preview.headers && original_headers == self.original_headers,
            tr!(
                "列名が変わりました",
                "Headers changed",
                "列名已更改",
                "열 이름 변경됨"
            )
        );
        let headers = plan.headers(&names)?;
        let mut map = BTreeMap::<Row, Vec<State>>::new();
        let mut count = 0;
        while let Some(row) = input.next()? {
            progress.check()?;
            count += 1;
            let keys = plan.keys.iter().map(|&i| row[i].clone()).collect();
            let states = map
                .entry(keys)
                .or_insert_with(|| plan.metrics.iter().map(|_| State::default()).collect());
            for (state, m) in states.iter_mut().zip(&plan.metrics) {
                state.add(m, &row[m.col]).with_context(|| {
                    format!(
                        "{} {count} · {}",
                        tr!("データ行", "Data record", "数据行", "데이터 행"),
                        names[m.col]
                    )
                })?;
            }
            progress.rows.store(count, Ordering::Relaxed);
        }
        self.unchanged()?;
        let groups = map.len();
        let mut file = NamedTempFile::new()?;
        let mut writer = WriterBuilder::new()
            .delimiter(plan.output.delimiter())
            .from_writer(file.as_file_mut());
        writer.write_record(&headers)?;
        let mut rows = vec![];
        for (mut row, states) in map {
            progress.check()?;
            row.extend(
                states
                    .into_iter()
                    .zip(&plan.metrics)
                    .map(|(state, m)| state.finish(m)),
            );
            writer.write_record(&row)?;
            if rows.len() < LIMIT {
                rows.push(row)
            }
        }
        writer.flush()?;
        drop(writer);
        let bytes = file.as_file().metadata()?.len();
        Ok(Report {
            preview: Preview { headers, rows },
            count,
            groups,
            bytes,
            file,
        })
    }
}

impl Report {
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut staged = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        let mut source = self.file.reopen()?;
        io::copy(&mut source, &mut staged)?;
        staged.flush()?;
        staged.as_file().sync_all()?;
        staged
            .persist_noclobber(path)
            .map_err(|e| e.error)
            .context(tr!(
                "新規ファイルを作成できません。未使用の名前を指定してください",
                "Cannot create file. Choose an unused name.",
                "无法创建文件，请使用新文件名",
                "파일을 만들 수 없습니다. 새 이름을 선택하세요"
            ))?;
        Ok(())
    }
}

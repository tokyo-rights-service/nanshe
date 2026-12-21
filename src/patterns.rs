//! Named aggregation plans. Only the column schema and settings go to disk.
use crate::{
    aggregate::Op,
    table::{Plan, Row, Source},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs, io,
    path::Path,
};

const FILE: &str = "patterns-v1.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pattern {
    pub name: String,
    pub auto: bool,
    header: bool,
    columns: Row,
    #[serde(skip_serializing_if = "Option::is_none")]
    original_headers: Option<Row>,
    plan: Plan,
}

impl Pattern {
    pub fn new(name: &str, auto: bool, source: &Source, plan: &Plan) -> Self {
        Self {
            name: name.trim().to_owned(),
            auto,
            header: source.options.header,
            columns: source.preview.headers.clone(),
            original_headers: source.original_headers.clone(),
            plan: plan.clone(),
        }
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            !self.name.trim().is_empty()
                && !self.columns.is_empty()
                && self.columns.iter().collect::<HashSet<_>>().len() == self.columns.len()
                && self
                    .plan
                    .metrics
                    .iter()
                    .filter(|m| m.op == Op::Rows)
                    .count()
                    <= 1,
            "Invalid pattern: {}",
            self.name
        );
        self.plan.headers(&self.columns)?;
        Ok(())
    }

    // Match the entire schema, including unused columns. For a headerless file
    // column position is the only identity available.
    fn matches(&self, header: bool, columns: &[String], original: &Option<Row>) -> bool {
        if self.original_headers != *original {
            return false;
        }
        self.header == header
            && self.columns.len() == columns.len()
            && (!header || {
                let names: HashSet<_> = columns.iter().collect();
                self.columns.iter().all(|c| names.contains(c))
            })
    }

    pub fn apply(&self, source: &Source) -> Option<Plan> {
        let columns = &source.preview.headers;
        if !self.matches(source.options.header, columns, &source.original_headers) {
            return None;
        }
        let mut plan = self.plan.clone();
        if self.header && columns != &self.columns {
            let position: HashMap<_, _> = columns.iter().enumerate().map(|(i, c)| (c, i)).collect();
            let remap = |idx: usize| position[&self.columns[idx]];
            for key in &mut plan.keys {
                *key = remap(*key);
            }
            for m in &mut plan.metrics {
                if m.op != Op::Rows {
                    m.col = remap(m.col);
                }
            }
        }
        Some(plan)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patterns {
    pub items: Vec<Pattern>,
}
impl Patterns {
    pub fn load(dir: Option<&Path>) -> Result<Self> {
        let Some(dir) = dir else {
            return Ok(Self::default());
        };
        let path = dir.join(FILE);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        let catalog: Self = serde_json::from_slice(&bytes).context(FILE)?;
        let mut names = HashSet::new();
        for (i, p) in catalog.items.iter().enumerate() {
            p.validate()?;
            ensure!(
                names.insert(&p.name)
                    && (!p.auto
                        || !catalog.items[..i].iter().any(|other| other.auto
                            && other.matches(p.header, &p.columns, &p.original_headers))),
                "Conflicting patterns: {}",
                p.name
            );
        }
        Ok(catalog)
    }

    pub fn register(&mut self, dir: Option<&Path>, p: Pattern) -> Result<()> {
        p.validate()?;
        ensure!(
            !self.items.iter().any(|other| other.name == p.name),
            tr!(
                "同名のパターンがあります",
                "That pattern name is in use",
                "已存在同名模式",
                "같은 이름이 이미 있습니다"
            )
        );
        let mut next = self.clone();
        if p.auto {
            for old in &mut next.items {
                if old.matches(p.header, &p.columns, &p.original_headers) {
                    old.auto = false;
                }
            }
        }
        next.items.insert(0, p);
        self.commit(dir, next)
    }

    pub fn remove(&mut self, dir: Option<&Path>, index: usize) -> Result<()> {
        let mut next = self.clone();
        next.items.remove(index);
        self.commit(dir, next)
    }

    fn commit(&mut self, dir: Option<&Path>, next: Self) -> Result<()> {
        let dir = dir.context(tr!(
            "設定フォルダがありません",
            "No settings folder",
            "找不到设置文件夹",
            "설정 폴더가 없습니다"
        ))?;
        fs::create_dir_all(dir)?;
        // Don't overwrite a corrupted file or edits made by another instance.
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("patterns.lock"))?;
        lock.try_lock()?;
        ensure!(
            *self == Self::load(Some(dir))?,
            tr!(
                "他のウィンドウでパターンが変更されました。再起動してください。",
                "Patterns changed in another window. Restart nanshe.",
                "其他窗口已修改模式。请重新启动。",
                "다른 창에서 패턴이 변경되었습니다. 다시 시작하세요."
            )
        );
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(tmp.as_file_mut(), &next)?;
        tmp.as_file().sync_all()?;
        tmp.persist(dir.join(FILE)).map_err(|e| e.error)?;
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        aggregate::Metric,
        table::{Format, Import, Progress},
    };
    use encoding_rs::UTF_8;
    use tempfile::tempdir;

    fn source(dir: &Path, text: &str, header: bool) -> Source {
        let path = dir.join("private.csv");
        fs::write(&path, text).unwrap();
        Source::open(
            path,
            Import {
                format: Format::Csv,
                header,
                encoding: UTF_8,
            },
        )
        .unwrap()
    }

    fn plan() -> Plan {
        let mut percentile = Metric::new(1, Op::Percentile);
        percentile.percentile = 75;
        percentile.alias = "金額 P75".into();
        let mut join = Metric::new(3, Op::Join);
        join.separator = "、".into();
        Plan {
            keys: vec![2, 0],
            metrics: vec![percentile, join, Metric::new(0, Op::Rows)],
            output: Format::Tsv,
        }
    }

    #[test]
    fn matching_after_restart_preserves_full_plan_and_output_order() {
        let d = tempdir().unwrap();
        let dir = Some(d.path());
        let original = source(
            d.path(),
            "shop,value,month,label\n01,3,Apr,private-value\n",
            true,
        );
        let mut store = Patterns::default();
        store
            .register(dir, Pattern::new("月別", true, &original, &plan()))
            .unwrap();
        let persisted = fs::read_to_string(d.path().join(FILE)).unwrap();
        assert!(!persisted.contains("private"));
        let loaded = Patterns::load(dir).unwrap();
        let p = &loaded.items[0];
        assert!(p.auto);
        assert_eq!(p.apply(&original).unwrap(), plan());
        let shuffled = source(
            d.path(),
            "value,label,shop,month\n4,a,01,Apr\n8,b,01,Apr\n",
            true,
        );
        let applied = p.apply(&shuffled).unwrap();
        let r = shuffled.run(&applied, &Progress::default()).unwrap();
        assert_eq!(
            r.preview.headers,
            ["month", "shop", "金額 P75", "label_join", "rows"]
        );
        assert_eq!(r.preview.rows[0], ["Apr", "01", "7", "a、b", "2"]);
        let out = d.path().join("out.tsv");
        r.save(&out).unwrap();
        assert!(
            fs::read_to_string(out)
                .unwrap()
                .ends_with("Apr\t01\t7\ta、b\t2\n")
        );
        for different in [
            "month,shop,value",
            "month,shop,value,label,extra",
            "month,shop,value,other",
        ] {
            assert!(p.apply(&source(d.path(), different, true)).is_none());
        }
    }

    #[test]
    fn positional_and_ambiguous_headers_cannot_match_unrelated_named_columns() {
        let d = tempdir().unwrap();
        let src = |text, header| source(d.path(), text, header);
        let p = Pattern::new("列番号", true, &src("a,b,c,d", false), &plan());
        assert_eq!(p.apply(&src("1,2,3,4", false)), Some(plan()));
        assert!(p.apply(&src("1,2,3", false)).is_none());
        assert!(p.apply(&src("C1,C2,C3,C4", true)).is_none());
        let ambiguous = Pattern::new("重複", true, &src("a,a,,b", true), &plan());
        assert!(ambiguous.apply(&src("a,a,,b", true)).is_some());
        assert!(ambiguous.apply(&src("a,a_2,C3,b", true)).is_none());
        assert!(ambiguous.apply(&src("b,a,,a", true)).is_none());
    }

    #[test]
    fn only_one_auto_per_schema_and_delete_is_durable() {
        let d = tempdir().unwrap();
        let dir = Some(d.path());
        let mut store = Patterns::default();
        for (name, auto, schema) in [
            ("a", true, "a,b,c,d"),
            ("b", true, "q,r,s,t"),
            ("c", true, "d,b,a,c"),
            ("d", false, "a,b,c,d"),
        ] {
            store
                .register(
                    dir,
                    Pattern::new(name, auto, &source(d.path(), schema, true), &plan()),
                )
                .unwrap();
        }
        assert_eq!(
            store.items.iter().map(|p| p.auto).collect::<Vec<_>>(),
            [false, true, true, false]
        );
        assert!(store.register(dir, store.items[0].clone()).is_err());
        store.remove(dir, 1).unwrap();
        let loaded = Patterns::load(dir).unwrap();
        assert_eq!(store, loaded);
        assert_eq!(loaded.items.len(), 3);
        assert!(!loaded.items.iter().any(|p| p.name == "c"));
    }

    #[test]
    fn invalid_or_concurrently_changed_storage_is_not_overwritten() {
        let d = tempdir().unwrap();
        let dir = Some(d.path());
        let p = Pattern::new("one", true, &source(d.path(), "a,b,c,d", true), &plan());
        let mut stale = Patterns::default();
        let mut other = stale.clone();
        other.register(dir, p.clone()).unwrap();
        assert!(stale.register(dir, p.clone()).is_err());
        assert_eq!(Patterns::load(dir).unwrap(), other);
        fs::write(d.path().join(FILE), "{").unwrap();
        assert!(Patterns::load(dir).is_err());
        assert!(stale.register(dir, p).is_err());
        assert_eq!(fs::read_to_string(d.path().join(FILE)).unwrap(), "{");
        assert!(stale.items.is_empty());
    }
}

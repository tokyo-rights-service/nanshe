//! Per-group state. Decimal values are integers in units of 10^-18.
//! Only order statistics and operations on distinct values retain collections.
use anyhow::{Result, ensure};
use num_bigint::BigInt;
use std::collections::BTreeMap;

macro_rules! operations {
    ($($name:ident => ($id:literal, $ja:literal, $en:literal, $zh:literal, $ko:literal)),+ $(,)?) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
        pub enum Op { $(#[serde(rename = $id)] $name),+ }
        impl Op {
            pub const ALL: &'static [Op] = &[$(Self::$name),+];
            pub fn id(self)-> &'static str {match self {$(Self::$name => $id),+}}
            pub fn label(self)-> &'static str {match self {$(Self::$name => tr!($ja,$en,$zh,$ko)),+}}
        }
    }
}
operations! {
 Rows=>("rows","行数","Row count","行数","행 수"),
 Sum=>("sum","合計","Sum","求和","합계"),
 Mean=>("mean","平均","Mean","平均值","평균"),
 Min=>("min","最小値","Minimum","最小值","최솟값"),
 Max=>("max","最大値","Maximum","最大值","최댓값"),
 Range=>("range","範囲（最大−最小）","Range","极差","범위"),
 Median=>("median","中央値","Median","中位数","중앙값"),
 Percentile=>("percentile","パーセンタイル","Percentile","百分位数","백분위수"),
 Count=>("count","空欄以外の件数","Nonempty count","非空计数","비어 있지 않은 수"),
 Empty=>("empty","空欄数","Empty count","空值计数","빈 값 수"),
 Distinct=>("distinct","ユニーク件数","Distinct count","去重计数","고유 값 수"),
 Mode=>("mode","最頻値","Mode","众数","최빈값"),
 First=>("first","先頭","First","首项","첫 값"),
 Last=>("last","末尾","Last","末项","마지막 값"),
 FirstValue=>("first_value","先頭（空欄除外）","First nonempty","首个非空值","첫 번째 비어 있지 않은 값"),
 LastValue=>("last_value","末尾（空欄除外）","Last nonempty","末个非空值","마지막 비어 있지 않은 값"),
 TextMin=>("text_min","文字列の最小","Text minimum","文本最小值","텍스트 최솟값"),
 TextMax=>("text_max","文字列の最大","Text maximum","文本最大值","텍스트 최댓값"),
 Join=>("join","連結","Join","拼接","연결"),
 Unique=>("unique","重複を除いて連結","Join distinct","去重拼接","중복 없이 연결"),
 Variance=>("var_pop","母分散","Population variance","总体方差","모분산"),
 SampleVar=>("var_samp","標本分散（n−1）","Sample variance","样本方差","표본분산"),
 Std=>("std_pop","母標準偏差","Population std. dev.","总体标准差","모표준편차"),
 SampleStd=>("std_samp","標本標準偏差（n−1）","Sample std. dev.","样本标准差","표본표준편차"),
}
use Op::*;

impl Op {
    pub fn requires_number(self) -> bool {
        matches!(
            self,
            Sum | Mean
                | Min
                | Max
                | Range
                | Median
                | Percentile
                | Variance
                | SampleVar
                | Std
                | SampleStd
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Metric {
    pub col: usize,
    pub op: Op,
    pub alias: String,
    pub percentile: u8,
    pub separator: String,
}
impl Metric {
    pub fn new(col: usize, op: Op) -> Self {
        Self {
            col,
            op,
            alias: String::new(),
            percentile: 95,
            separator: " | ".into(),
        }
    }
    pub fn name(&self, headers: &[String]) -> String {
        if !self.alias.trim().is_empty() {
            return self.alias.clone();
        }
        match self.op {
            Rows => "rows".into(),
            Percentile => format!("{}_p{}", headers[self.col], self.percentile),
            _ => format!("{}_{}", headers[self.col], self.op.id()),
        }
    }
}

const SCALE: usize = 18;
pub fn parse(value: &str) -> Result<BigInt> {
    let s = value.trim();
    let digits = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (a, b) = digits.split_once('.').unwrap_or((digits, ""));
    ensure!(
        a.len() <= 80
            && b.len() <= SCALE
            && !digits.is_empty()
            && digits != "."
            && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()),
        tr!(
            "小数形式を確認してください",
            "Expected a decimal number",
            "请检查十进制数格式",
            "십진수 형식을 확인하세요"
        )
    );
    let n = format!("{a}{b:0<SCALE$}").parse::<BigInt>()?;
    Ok(if s.starts_with('-') { -n } else { n })
}

fn decimal(n: BigInt) -> String {
    let digits = format!("{:0>19}", n.magnitude());
    let (a, b) = digits.split_at(digits.len() - SCALE);
    let sign = if n.sign() == num_bigint::Sign::Minus {
        "-"
    } else {
        ""
    };
    format!("{sign}{a}.{b}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

fn divide(n: BigInt, d: BigInt) -> BigInt {
    let offset = &d / 2u8;
    if n.sign() == num_bigint::Sign::Minus {
        (n - offset) / d
    } else {
        (n + offset) / d
    }
}

#[derive(Default)]
pub struct State {
    n: u64,
    total: BigInt,
    squares: BigInt,
    low: BigInt,
    high: BigInt,
    values: Vec<BigInt>,
    counts: BTreeMap<String, u64>,
    text: String,
}
impl State {
    pub fn add(&mut self, m: &Metric, s: &str) -> Result<()> {
        match m.op {
            Rows => {}
            Empty => {
                self.n += s.is_empty() as u64;
                return Ok(());
            }
            First | Last => {
                if self.n == 0 || m.op == Last {
                    s.clone_into(&mut self.text)
                }
            }
            _ if s.is_empty() => return Ok(()),
            Count => {}
            FirstValue | LastValue | TextMin | TextMax => {
                if self.n == 0
                    || m.op == LastValue
                    || (m.op == TextMin && s < self.text.as_str())
                    || (m.op == TextMax && s > self.text.as_str())
                {
                    s.clone_into(&mut self.text)
                }
            }
            Mode | Distinct | Join | Unique => {
                let append = if m.op == Join {
                    true
                } else {
                    let count = self.counts.entry(s.to_owned()).or_default();
                    *count += 1;
                    m.op == Unique && *count == 1
                };
                if append {
                    if !self.text.is_empty() {
                        self.text.push_str(&m.separator)
                    }
                    self.text.push_str(s)
                }
            }
            op => {
                let v = parse(s)?;
                match op {
                    Median | Percentile => self.values.push(v),
                    Min | Max | Range => {
                        if self.n == 0 || v < self.low {
                            self.low = v.clone()
                        }
                        if self.n == 0 || v > self.high {
                            self.high = v
                        }
                    }
                    _ => {
                        if !matches!(op, Sum | Mean) {
                            self.squares += &v * &v
                        }
                        self.total += v;
                    }
                }
            }
        }
        self.n += 1;
        Ok(())
    }
    pub fn finish(mut self, m: &Metric) -> String {
        match m.op {
            Rows | Count | Empty => self.n.to_string(),
            Distinct => self.counts.len().to_string(),
            _ if self.n == 0 => String::new(),
            Mode => self.counts.into_iter().rev().max_by_key(|x| x.1).unwrap().0,
            Sum => decimal(self.total),
            Mean => decimal(divide(self.total, self.n.into())),
            Min => decimal(self.low),
            Max => decimal(self.high),
            Range => decimal(self.high - self.low),
            Median | Percentile => {
                self.values.sort_unstable();
                let p = if m.op == Median {
                    50
                } else {
                    m.percentile as usize
                };
                let pos = p * (self.values.len() - 1);
                let lower = &self.values[pos / 100];
                let upper = &self.values[pos.div_ceil(100)];
                decimal(divide(
                    lower * (100 - pos % 100) + upper * (pos % 100),
                    100.into(),
                ))
            }
            Variance | SampleVar | Std | SampleStd => {
                let df = self.n - u64::from(matches!(m.op, SampleVar | SampleStd));
                if df == 0 {
                    return String::new();
                }
                let num = self.squares * self.n - &self.total * &self.total;
                let den = BigInt::from(self.n) * df;
                if matches!(m.op, Std | SampleStd) {
                    // Round the root by testing the midpoint before division.
                    let root = (&num / &den).sqrt();
                    let mid = &root * 2u8 + 1u8;
                    decimal(if num * 4u8 >= den * &mid * &mid {
                        root + 1u8
                    } else {
                        root
                    })
                } else {
                    decimal(divide(num, den * BigInt::from(10u8).pow(SCALE as u32)))
                }
            }
            _ => self.text,
        }
    }
}

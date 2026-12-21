use super::{
    aggregate::{
        Metric,
        Op::{self, *},
        State,
    },
    table::*,
};
use encoding_rs::{SHIFT_JIS, UTF_8};
use std::{fs, path::Path, sync::atomic::Ordering};
use tempfile::tempdir;

#[test]
fn welcome_texture_has_clear_edges_and_opaque_details() {
    let rgba = include_bytes!(concat!(env!("OUT_DIR"), "/mascot.rgba"));
    let (pixels, remainder) = rgba.as_chunks::<4>();
    assert!(remainder.is_empty());
    assert_eq!(pixels.len(), 396 * 600);
    for (i, pixel) in pixels.iter().enumerate() {
        let (x, y) = (i % 396, i / 396);
        if x == 0 || x == 395 || y == 0 || y == 599 {
            assert_eq!(*pixel, [0; 4], "edge at {x},{y}");
        }
        assert!(pixel[..3].iter().all(|&channel| channel <= pixel[3]));
    }
    let alpha = |x: usize, y: usize| pixels[y * 396 + x][3];
    assert_eq!(alpha(192, 152), 255); // face
    assert_eq!(alpha(268, 214), 255); // light table cell
    assert_eq!(alpha(156, 494), 255); // shadow
    assert_eq!(alpha(72, 471), 0); // gap between the bird's legs
}

fn csv() -> Import {
    Import {
        format: Format::Csv,
        header: true,
        encoding: UTF_8,
    }
}
fn open(dir: &Path, data: &str) -> Source {
    let path = dir.join("file.csv");
    fs::write(&path, data).unwrap();
    Source::open(path, csv()).unwrap()
}
fn plan(keys: &[usize], ops: &[Op]) -> Plan {
    Plan {
        keys: keys.to_vec(),
        metrics: ops.iter().map(|&op| Metric::new(0, op)).collect(),
        output: Format::Csv,
    }
}
fn reduce(op: Op, data: &[&str]) -> String {
    let mut state = State::default();
    let m = Metric::new(0, op);
    for value in data {
        state.add(&m, value).unwrap()
    }
    state.finish(&m)
}

#[test]
fn input_format_uses_extensions_and_unquoted_delimiters() {
    let dir = tempdir().unwrap();
    for (name, text, expected, width) in [
        ("a.CsV", "a\tb\n", Format::Csv, 1),
        ("a.TSV", "a,b\n", Format::Tsv, 1),
        ("single.txt", "name\nAda\n", Format::Tsv, 1),
        ("a.TxT", "\u{feff}\r\n\"a,b\"\tc\r\n", Format::Tsv, 2),
        ("a.txt", "\"a\"\"\tb\nc\",d\n", Format::Csv, 2),
        ("orders", "product\tamount\n", Format::Tsv, 2),
        ("data", "a,b\n", Format::Csv, 2),
        ("sales.dat", "a,b\tc\n", Format::Tsv, 2),
    ] {
        let path = dir.path().join(name);
        fs::write(&path, text).unwrap();
        assert_eq!(Format::detect(&path).unwrap(), expected, "{name}");
        let src = Source::open(
            path,
            Import {
                format: expected,
                ..csv()
            },
        )
        .unwrap();
        assert_eq!(src.preview.headers.len(), width, "{name}");
    }
}

#[test]
fn txt_and_extensionless_tables_aggregate_and_save() {
    let dir = tempdir().unwrap();
    for name in ["sales.TXT", "sales", "sales.data"] {
        let path = dir.path().join(name);
        let text = "store\tunits\n01\t1\n01\t2\n";
        fs::write(&path, text).unwrap();
        let format = Format::detect(&path).unwrap();
        let src = Source::open(path.clone(), Import { format, ..csv() }).unwrap();
        let result = src
            .run(
                &Plan {
                    keys: vec![0],
                    metrics: vec![Metric::new(1, Sum)],
                    output: format,
                },
                &Progress::default(),
            )
            .unwrap();
        let dest = dir.path().join(format!("{name}.tsv"));
        result.save(&dest).unwrap();
        assert!(fs::read_to_string(dest).unwrap().ends_with("01\t3\n"));
        assert_eq!(fs::read_to_string(path).unwrap(), text);
    }
}

#[test]
fn unknown_text_and_binary_files_do_not_pass_as_tables() {
    let dir = tempdir().unwrap();
    for (name, bytes) in [
        ("README", &b"plain text\n"[..]),
        ("note.log", b"\"not,a,table\"\n"),
        ("book.xlsx", b"PK\x03\x04x,y"),
        ("image.TXT", b"abc\tdef\x00"),
        ("document.pdf", b"%PDF-1.4\nfoo,bar"),
        ("unknown", b""),
    ] {
        let path = dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        assert!(Format::detect(&path).is_err(), "{name}");
    }
}

#[test]
fn all_operations() {
    let expected = [
        (Rows, "5"),
        (Sum, "8"),
        (Mean, "2"),
        (Min, "1"),
        (Max, "3"),
        (Range, "2"),
        (Median, "2"),
        (Percentile, "2.85"),
        (Count, "4"),
        (Empty, "1"),
        (Distinct, "3"),
        (Mode, "2"),
        (First, ""),
        (Last, "2"),
        (FirstValue, "3"),
        (LastValue, "2"),
        (TextMin, "1"),
        (TextMax, "3"),
        (Join, "3 | 1 | 2 | 2"),
        (Unique, "3 | 1 | 2"),
        (Variance, "0.5"),
        (SampleVar, "0.666666666666666667"),
        (Std, "0.707106781186547524"),
        (SampleStd, "0.816496580927726033"),
    ];
    assert_eq!(expected.len(), Op::ALL.len());
    for (op, value) in expected {
        assert_eq!(reduce(op, &["", "3", "1", "2", "2"]), value, "{op:?}")
    }
    assert_eq!(reduce(Mode, &["z", "a"]), "a");
    assert_eq!(reduce(SampleStd, &["1"]), "");
    assert_eq!(reduce(Sum, &["", ""]), "");
    assert_eq!(reduce(Last, &["a", ""]), "");
    assert_eq!(reduce(TextMin, &["10", "2"]), "10");
}
#[test]
fn decimal_precision_and_negative_rounding() {
    assert_eq!(
        reduce(Sum, &["9007199254740993.1", "+.2", "-0.01"]),
        "9007199254740993.29"
    );
    assert_eq!(
        reduce(Mean, &["-0.000000000000000001", "0"]),
        "-0.000000000000000001"
    );
    assert_eq!(
        reduce(Median, &["-0.000000000000000001", "0"]),
        "-0.000000000000000001"
    );
    assert_eq!(reduce(Range, &["-5", "-9.5"]), "4.5");
    for bad in [
        "-",
        ".",
        "NaN",
        "1,234",
        "1.0.0",
        "1e5",
        "0.0000000000000000001",
    ] {
        assert!(super::aggregate::parse(bad).is_err());
    }
}
#[test]
fn sample_and_no_overwrite() {
    let dir = tempdir().unwrap();
    let data = include_str!("../examples/orders.csv");
    let src = open(dir.path(), data);
    let mut p = plan(&[0, 1], &[Rows]);
    p.metrics.insert(0, Metric::new(2, Sum));
    p.metrics.insert(1, Metric::new(3, Sum));
    let r = src.run(&p, &Progress::default()).unwrap();
    assert_eq!((r.count, r.groups, r.bytes), (108, 9, 215));
    assert_eq!(r.preview.rows[0], ["01", "Bagel", "99", "297", "12"]);
    assert!(r.save(&src.path).is_err());
    assert_eq!(fs::read_to_string(src.path).unwrap(), data);
    let dest = dir.path().join("out.csv");
    r.save(&dest).unwrap();
    assert!(r.save(&dest).is_err());
    assert_eq!(fs::metadata(dest).unwrap().len(), r.bytes);
}
#[test]
fn tsv_roundtrip_quotes_bom_and_key_order() {
    let dir = tempdir().unwrap();
    let src = open(
        dir.path(),
        "\u{feff}\"price\",id,store\r\n1,01,\"A,\t\"\"B\nC\"\r\n2,01,\"A,\t\"\"B\nC\"\r\n0,1,A\r\n",
    );
    let mut p = plan(&[2, 1], &[Sum]);
    p.output = Format::Tsv;
    p.metrics[0].alias = "total".into();
    let r = src.run(&p, &Progress::default()).unwrap();
    let path = dir.path().join("result.tsv");
    r.save(&path).unwrap();
    let result = Source::open(
        path,
        Import {
            format: Format::Tsv,
            ..csv()
        },
    )
    .unwrap();
    assert_eq!(result.preview.headers, ["store", "id", "total"]);
    assert_eq!(result.preview.rows[1], ["A,\t\"B\nC", "01", "3"]);
}
#[test]
fn no_header_shift_jis_and_deduplication() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("例.tsv");
    fs::write(&path, SHIFT_JIS.encode("東京\t1\n東京\t2\n大阪\t3\n").0).unwrap();
    let mut options = Import {
        format: Format::Tsv,
        header: false,
        encoding: UTF_8,
    };
    assert!(Source::open(path.clone(), options).is_err());
    options.encoding = SHIFT_JIS;
    let src = Source::open(path, options).unwrap();
    assert_eq!(src.preview.headers, ["C1", "C2"]);
    let r = src.run(&plan(&[0], &[]), &Progress::default()).unwrap();
    assert_eq!((r.count, r.groups), (3, 2));
}
#[test]
fn malformed_input_and_changed_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("file.csv");
    for data in ["", "a,b\n1,2,3", "a\n\"open", "a\n\"abc\"x", "a\nb\"c"] {
        fs::write(&path, data).unwrap();
        assert!(Source::open(path.clone(), csv()).is_err(), "{data}");
    }
    let src = open(dir.path(), "a,a,\ntext,2,3\n");
    assert_eq!(src.preview.headers, ["a", "a_2", "C3"]);
    for p in [
        plan(&[], &[Sum]),
        plan(&[], &[Rows, Rows]),
        plan(&[], &[]),
        plan(&[4], &[]),
    ] {
        assert!(src.run(&p, &Progress::default()).is_err());
    }
    fs::write(path, "changed").unwrap();
    assert!(src.run(&plan(&[], &[Rows]), &Progress::default()).is_err());
}
#[test]
fn preview_does_not_limit_export_and_cancel_works() {
    let dir = tempdir().unwrap();
    let mut data = String::from("id\n");
    for i in 0..501 {
        data.push_str(&format!("{i}\n"))
    }
    let src = open(dir.path(), &data);
    let p = plan(&[0], &[Rows]);
    let progress = Progress::default();
    progress.cancel.store(true, Ordering::Relaxed);
    assert!(src.run(&p, &progress).is_err());
    let r = src.run(&p, &Progress::default()).unwrap();
    assert_eq!(src.preview.rows.len(), LIMIT);
    assert_eq!(r.preview.rows.len(), LIMIT);
    let dest = dir.path().join("all.csv");
    r.save(&dest).unwrap();
    assert_eq!(fs::read_to_string(dest).unwrap().lines().count(), 502);
    let all = src.run(&plan(&[], &[Sum]), &Progress::default()).unwrap();
    assert_eq!(all.preview.rows[0], ["125250"]);
}

#[test]
#[ignore = "writes one million synthetic records"]
fn million_rows() {
    use std::io::Write;
    let dir = tempdir().unwrap();
    let path = dir.path().join("million.csv");
    let mut file = std::io::BufWriter::new(fs::File::create(&path).unwrap());
    writeln!(file, "value,shop,item").unwrap();
    for i in 0..1_000_000 {
        writeln!(file, "0.1,{},{}", i % 100, i % 7).unwrap()
    }
    file.flush().unwrap();
    let src = Source::open(path, csv()).unwrap();
    let r = src
        .run(&plan(&[1, 2], &[Sum, Rows]), &Progress::default())
        .unwrap();
    assert_eq!((r.count, r.groups), (1_000_000, 700));
    assert!(r.bytes < src.bytes);
    println!("{} -> {} bytes", src.bytes, r.bytes);
}

mod windows_resource;

use image::{
    ExtendedColorType, Rgba, RgbaImage,
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::{FilterType, crop_imm, resize},
};
use std::{env, fs, path::PathBuf};

fn main() {
    for path in ["build.rs", "windows_resource.rs", "assets/nanshe.png"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sheet = image::open("assets/nanshe.png")
        .expect("nanshe brand sheet")
        .into_rgba8();
    assert_eq!(
        sheet.dimensions(),
        (1254, 1254),
        "check brand sheet coordinates"
    );

    // The left panel contains the full mascot and the original wordmark.
    let mut panel = crop_imm(&sheet, 41, 10, 792, 1200).to_image();
    prepare_welcome_art(&mut panel);
    let mascot = resize(&panel, 396, 600, FilterType::Triangle);
    fs::write(out.join("mascot.rgba"), mascot.as_raw()).unwrap();

    // Pack the lower-right app badge with transparent corners for desktop launchers.
    let mut badge = crop_imm(&sheet, 854, 662, 316, 303).to_image();
    for (x, y, pixel) in badge.enumerate_pixels_mut() {
        let dx = x.abs_diff(x.clamp(75, 240)) as f32;
        let dy = y.abs_diff(y.clamp(75, 227)) as f32;
        pixel[3] = (255.0 * (75.0 - dx.hypot(dy)).clamp(0.0, 1.0)) as u8;
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        swift_app();
    }
    let windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let mut frames = Vec::new();
    for size in [16, 24, 32, 48, 64, 128, 256] {
        let icon = resize(&badge, size, size, FilterType::Lanczos3);
        if size == 256 {
            fs::write(out.join("icon.rgba"), icon.as_raw()).unwrap();
            if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
                icon.save(out.join("nanshe.png"))
                    .expect("write macOS app icon");
            }
        }
        if windows {
            frames.push(
                IcoFrame::as_png(icon.as_raw(), size, size, ExtendedColorType::Rgba8).unwrap(),
            );
        }
    }
    if windows {
        let ico = out.join("nanshe.ico");
        IcoEncoder::new(fs::File::create(&ico).unwrap())
            .encode_images(&frames)
            .unwrap();
        windows_resource::embed(&ico);
    }
}

// Premultiply at full resolution to avoid a cream fringe when downsampling.
fn prepare_welcome_art(panel: &mut RgbaImage) {
    const LOGO_Y: u32 = 1006;
    const SHADOW_Y: u32 = 945;
    // Only remove paper reachable from the outside. The tables, face and
    // clothing contain similar colors enclosed by the brown outlines.
    // The bird and the shadow enclose two more patches of paper.
    let mut stack = vec![(0_u32, 0_u32), (145, 942), (191, 941)];
    while let Some((x, y)) = stack.pop() {
        if y >= LOGO_Y || x >= panel.width() {
            continue;
        }
        let pixel = &mut panel[(x, y)];
        if pixel[3] != 255 || pixel[2] < 70 {
            continue;
        }
        if pixel[2] >= 217 {
            *pixel = Rgba([0; 4]);
            stack.extend([
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ]);
        } else if y < SHADOW_Y {
            // Estimate the paper contribution between brown ink (blue ~30)
            // and paper (blue ~230). Keep the pale shadow below the feet.
            let paper = (u16::from(pixel[2] - 30) * 255 / 200) as u8;
            for channel in &mut pixel.0 {
                *channel = channel.saturating_sub(paper);
            }
        }
    }

    // Store the single-color lettering as a mask for theme-aware tinting.
    for pixel in panel.rows_mut().skip(LOGO_Y as usize).flatten() {
        let alpha = u16::from(227_u8.saturating_sub(pixel[2])) * 255 / 214;
        *pixel = Rgba([alpha.min(255) as u8; 4]);
    }
}

// Adapted from nisaba (MIT).
// Only desktop builds for macOS need Swift. Link the UI into the executable
// so the command-line build and the signed bundle use the same code.
fn swift_app() {
    use std::process::Command;
    let source = "src/macos";
    println!("cargo:rerun-if-changed={source}");
    println!("cargo:rerun-if-env-changed=DEVELOPER_DIR");
    println!("cargo:rerun-if-env-changed=SDKROOT");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        "x86_64" => "x86_64",
        arch => panic!("Unsupported macOS architecture {arch}"),
    };
    let xcrun = |args: &[&str]| {
        let result = Command::new("xcrun")
            .args(args)
            .output()
            .expect("run xcrun");
        assert!(
            result.status.success(),
            "Install the Xcode command line tools"
        );
        PathBuf::from(String::from_utf8(result.stdout).unwrap().trim())
    };
    let sdk = xcrun(&["--sdk", "macosx", "--show-sdk-path"]);
    let swift = xcrun(&["--find", "swiftc"]);
    let mut sources: Vec<_> = fs::read_dir(source)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "swift"))
        .collect();
    sources.sort();
    let mut compiler = Command::new(&swift);
    if env::var("PROFILE").unwrap() == "debug" {
        compiler.args(["-D", "DEBUG", "-Onone"]);
        println!("cargo:rerun-if-changed=tests/macos-ui.swift");
        sources.push(PathBuf::from("tests/macos-ui.swift"));
    } else {
        compiler.arg("-O");
    }
    let status = compiler
        .args(["-parse-as-library", "-emit-library", "-static", "-target"])
        .arg(format!("{arch}-apple-macosx13.0"))
        .arg("-sdk")
        .arg(&sdk)
        .arg("-module-cache-path")
        .arg(out.join("swift-cache"))
        .arg("-import-objc-header")
        .arg("src/macos/Core.h")
        .args(sources)
        .arg("-o")
        .arg(out.join("libNansheMac.a"))
        .status()
        .expect("run swiftc");
    assert!(status.success(), "Swift UI build failed");
    let runtime = swift
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("lib/swift/macosx");
    for dir in [out, runtime, sdk.join("usr/lib/swift")] {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
    println!("cargo:rustc-link-lib=static=NansheMac");
    println!("cargo:rustc-link-arg=-mmacosx-version-min=13.0");
    println!("cargo:rustc-link-arg-bin=nanshe=-Wl,-rpath,/usr/lib/swift");
}

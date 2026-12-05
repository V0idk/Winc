//! 构建脚本：把应用图标和版本信息嵌入 Windows 的 `winc.exe`，文件管理器、右键「打开方式」、
//! 文件关联和任务栏都从这里读取图标与应用名称。

#[path = "build_icon.rs"]
mod build_icon;

use std::env::{var, var_os};
use std::path::Path;
use std::process::Command;

/// 图标组的资源编号，运行时按此编号加载窗口图标（见 `App::resumed`）。
const ICON_GROUP: u16 = 1;
/// 应用图标的路径，相对于本 crate 的目录。
const ICO: &str = "../winc-app/assets/winc.ico";
/// 产品版本号文件的路径，相对于本 crate 的目录。
const VERSION: &str = "../../VERSION";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_icon.rs");
    println!("cargo:rerun-if-changed={ICO}");
    println!("cargo:rerun-if-changed={VERSION}");

    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let ico = std::fs::read(ICO).expect("读取应用图标");
    let version = std::fs::read_to_string(VERSION).expect("读取产品版本号");
    let res =
        build_icon::app_resources(&ico, ICON_GROUP, version.trim()).expect("生成 Windows 资源");
    let out = Path::new(&var("OUT_DIR").expect("Cargo 总是设置 OUT_DIR")).join("winc.res");
    std::fs::write(&out, res).expect("写入资源文件");
    let resource = if var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        let object = out.with_extension("o");
        compile_coff(&out, &object);
        object
    } else {
        out
    };
    println!("cargo:rustc-link-arg-bin=winc={}", resource.display());
}

/// MinGW 链接器使用 COFF 对象。交叉编译时优先找带目标前缀的 `windres`。
fn compile_coff(res: &Path, object: &Path) {
    println!("cargo:rerun-if-env-changed=WINDRES");
    let (prefix, format) = match var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => ("i686-w64-mingw32", "pe-i386"),
        Ok("x86_64") => ("x86_64-w64-mingw32", "pe-x86-64"),
        Ok("aarch64") => ("aarch64-w64-mingw32", "pe-aarch64-little"),
        arch => panic!("不支持的 Windows GNU 资源目标：{arch:?}"),
    };
    let run = |program: &std::ffi::OsStr| {
        Command::new(program)
            .args(["-J", "res", "-O", "coff", "-F", format])
            .arg(res)
            .arg(object)
            .status()
    };
    let status = match var_os("WINDRES") {
        Some(tool) => run(&tool),
        None => match run(std::ffi::OsStr::new(&format!("{prefix}-windres"))) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                run(std::ffi::OsStr::new("windres"))
            }
            result => result,
        },
    }
    .expect("运行 MinGW windres（可用 WINDRES 指定路径）");
    assert!(status.success(), "windres 未能生成图标资源：{status}");
}

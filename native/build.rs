// gives the windows program its icon and name, the mac takes them from the app bundle and linux from the .desktop file
fn main() {
    println!("cargo:rustc-check-cfg=cfg(monochrome_webview)");
    #[cfg(windows)]
    if std::env::var("TARGET").unwrap() == "x86_64-pc-windows-msvc" {
        monochrome_host();
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/app-icons/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app-icons/icon.ico");
        res.set("ProductName", "Mochy");
        res.set("FileDescription", "Mochy");
        let _ = res.compile();
    }
    #[cfg(not(windows))]
    cross_icon();
}

#[cfg(windows)]
fn monochrome_host() {
    use std::path::PathBuf;
    let sdk = PathBuf::from("../Mochy-Desktop-Installer-Kit/windows/sdk");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let source = PathBuf::from("src/backend/Monochrome.cs");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", sdk.display());
    if !sdk.is_dir() {
        println!("cargo:warning=Monochrome requires the installer kit WebView2 SDK");
        return;
    }
    let csc = PathBuf::from(std::env::var_os("WINDIR").unwrap())
        .join(r"Microsoft.NET\Framework64\v4.0.30319\csc.exe");
    let mut cmd = std::process::Command::new(csc);
    cmd.args(["/nologo", "/target:winexe", "/platform:x64", "/codepage:65001",
        "/r:System.Net.Http.dll", "/r:System.Web.Extensions.dll", "/r:System.Security.dll"]);
    for name in ["Microsoft.Web.WebView2.Core.dll", "Microsoft.Web.WebView2.WinForms.dll"] {
        std::fs::copy(sdk.join("lib/net462").join(name), out.join(name)).unwrap();
        cmd.arg(format!("/r:{}", out.join(name).display()));
    }
    std::fs::copy(sdk.join("runtimes/win-x64/native/WebView2Loader.dll"), out.join("WebView2Loader.dll")).unwrap();
    let status = cmd.arg(format!("/out:{}", out.join("Monochrome.exe").display()))
        .arg(r"src\backend\Monochrome.cs").status().unwrap();
    assert!(status.success(), "Monochrome WebView2 host compilation failed");
    println!("cargo:rustc-cfg=monochrome_webview");
}

// built for windows from a mac or linux there's no rc.exe, so the icon goes in as a ready .res file the msvc linker reads itself
#[cfg(not(windows))]
fn cross_icon() {
    let for_windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !for_windows || !msvc {
        return;
    }
    let Some(res) = std::fs::read("assets/app-icons/icon.ico").ok().and_then(|ico| icon_res(&ico)) else { return };
    let Ok(out) = std::env::var("OUT_DIR") else { return };
    let path = std::path::Path::new(&out).join("icon.res");
    if std::fs::write(&path, res).is_ok() {
        println!("cargo:rustc-link-arg-bins={}", path.display());
    }
}

// a .res file, an empty first entry, one icon entry per picture in the .ico, then the icon group that lists them
#[cfg(not(windows))]
fn icon_res(ico: &[u8]) -> Option<Vec<u8>> {
    let word = |i: usize| Some(u16::from_le_bytes(ico.get(i..i + 2)?.try_into().ok()?));
    let dword = |i: usize| Some(u32::from_le_bytes(ico.get(i..i + 4)?.try_into().ok()?) as usize);
    let count = word(4)?;
    let mut res = Vec::new();
    push_resource(&mut res, 0, 0, 0, &[]);
    let mut group = vec![0, 0, 1, 0];
    group.extend_from_slice(&count.to_le_bytes());
    for i in 0..count as usize {
        let entry = 6 + i * 16;
        let (size, offset) = (dword(entry + 8)?, dword(entry + 12)?);
        let id = i as u16 + 1;
        push_resource(&mut res, 3, id, 0x1010, ico.get(offset..offset + size)?);
        // the group keeps each picture's size, colours and byte count, then the id it was stored under
        group.extend_from_slice(ico.get(entry..entry + 12)?);
        group.extend_from_slice(&id.to_le_bytes());
    }
    push_resource(&mut res, 14, 1, 0x1030, &group);
    Some(res)
}

// one entry, data size, a 32 byte header naming its type and id by number, memory flags and language, then the data padded to four bytes
#[cfg(not(windows))]
fn push_resource(res: &mut Vec<u8>, kind: u16, id: u16, flags: u16, data: &[u8]) {
    let language: u16 = if kind == 0 { 0 } else { 0x0409 };
    res.extend_from_slice(&(data.len() as u32).to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    res.extend_from_slice(&[0xff, 0xff]);
    res.extend_from_slice(&kind.to_le_bytes());
    res.extend_from_slice(&[0xff, 0xff]);
    res.extend_from_slice(&id.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&flags.to_le_bytes());
    res.extend_from_slice(&language.to_le_bytes());
    res.extend_from_slice(&[0; 8]);
    res.extend_from_slice(data);
    while res.len() % 4 != 0 {
        res.push(0);
    }
}

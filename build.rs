//! Windows の exe にアイコン (resource ID 1) と manifest (PerMonitorV2 の DPI・Common Controls v6・UTF-8)
//! を 1 つの resource として埋める。
//!
//! `VERSIONINFO` は入れない (WiX の `link-picker.wxs` が `DefaultVersion` で版の無い exe を上書きする前提のため)。

use std::env;
use std::fs;
use std::path::PathBuf;

fn rc_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\"\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(ch),
        }
    }
    out
}

fn manifest_xml() -> String {
    let major = env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".into());
    let minor = env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "0".into());
    let patch = env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".into());
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
            "\r\n",
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3" manifestVersion="1.0">"#,
            "\r\n",
            r#"    <assemblyIdentity name="pollenjp.LinkPicker" type="win32" version="{major}.{minor}.{patch}.0"/>"#,
            "\r\n",
            r#"    <dependency>"#,
            "\r\n",
            r#"        <dependentAssembly>"#,
            "\r\n",
            r#"            <assemblyIdentity language="*" name="Microsoft.Windows.Common-Controls" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" type="win32" version="6.0.0.0"/>"#,
            "\r\n",
            r#"        </dependentAssembly>"#,
            "\r\n",
            r#"    </dependency>"#,
            "\r\n",
            r#"    <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">"#,
            "\r\n",
            r#"        <application>"#,
            "\r\n",
            r#"            <maxversiontested Id="10.0.18362.1"/>"#,
            "\r\n",
            r#"            <supportedOS Id="{{35138b9a-5d96-4fbd-8e2d-a2440225f93a}}"/>"#,
            "\r\n",
            r#"            <supportedOS Id="{{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}}"/>"#,
            "\r\n",
            r#"            <supportedOS Id="{{1f676c76-80e1-4239-95bb-83d0f6d0da78}}"/>"#,
            "\r\n",
            r#"            <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>"#,
            "\r\n",
            r#"        </application>"#,
            "\r\n",
            r#"    </compatibility>"#,
            "\r\n",
            r#"    <asmv3:application>"#,
            "\r\n",
            r#"        <asmv3:windowsSettings>"#,
            "\r\n",
            r#"            <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>"#,
            "\r\n",
            r#"            <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">permonitorv2</dpiAwareness>"#,
            "\r\n",
            r#"            <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>"#,
            "\r\n",
            r#"            <printerDriverIsolation xmlns="http://schemas.microsoft.com/SMI/2011/WindowsSettings">true</printerDriverIsolation>"#,
            "\r\n",
            r#"        </asmv3:windowsSettings>"#,
            "\r\n",
            r#"    </asmv3:application>"#,
            "\r\n",
            r#"    <asmv3:trustInfo>"#,
            "\r\n",
            r#"        <asmv3:security>"#,
            "\r\n",
            r#"            <asmv3:requestedPrivileges>"#,
            "\r\n",
            r#"                <asmv3:requestedExecutionLevel level="asInvoker" uiAccess="false"/>"#,
            "\r\n",
            r#"            </asmv3:requestedPrivileges>"#,
            "\r\n",
            r#"        </asmv3:security>"#,
            "\r\n",
            r#"    </asmv3:trustInfo>"#,
            "\r\n",
            r#"</assembly>"#,
            "\r\n",
        ),
        major = major,
        minor = minor,
        patch = patch
    )
}

fn main() {
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR が無い"));
        let manifest_path = out_dir.join("link-picker.manifest");
        let rc_path = out_dir.join("link-picker.rc");

        fs::write(&manifest_path, manifest_xml()).expect("manifest を書けない");

        let manifest_str = manifest_path
            .to_str()
            .expect("manifest のパスが UTF-8 でない");
        let rc = format!(
            "#pragma code_page(65001)\n1 ICON \"assets/icon.ico\"\n1 24 \"{}\"\n",
            rc_escape(manifest_str),
        );
        fs::write(&rc_path, rc).expect("resource script (.rc) を書けない");

        let mut res = winresource::WindowsResource::new();
        res.set_resource_file(rc_path.to_str().expect("rc のパスが UTF-8 でない"));
        res.compile_for("link-picker")
            .expect("Windows resource (アイコン・manifest) を埋められない");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
}

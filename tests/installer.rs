//! `installer/windows/link-picker.wxs` (MSI の形) を文字として読み、決めた形かと、アプリが書く登録の値・置くショートカットと
//! 同じかを確かめる (設計 2026-12-15 §5・§12)。WiX の無い OS でも流れる。MSI を作って入れる試験は
//! `tests/windows/msi-install.test.ps1` (GitHub の Windows の runner だけ)。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use link_picker::register::{
    CLASS_KEY, CLIENT_KEY, DISPLAY_NAME, MSI_INSTALL_DIR, MSI_KEY, RUN_KEY, registration,
};
use link_picker::shortcut;

const WXS: &str = include_str!("../installer/windows/link-picker.wxs");
const DIST_SOURCE: &str = include_str!("../internal/windowsdist/dist.go");
/// 版を変えても変えない (変えると、前の版を MSI で上げられない)。
const UPGRADE_CODE: &str = "DFF64A84-6A35-4FC2-9346-A654E5EF2BAC";
/// MSI が入れる exe (登録の値とショートカットの対象)。
const EXE: &str = "[INSTALLFOLDER]link-picker.exe";

type Attrs = BTreeMap<String, String>;

/// コメントを除いた wxs。
fn source() -> String {
    let mut out = String::new();
    let mut rest = WXS;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("-->")
            .expect("a comment that does not end")
            + start
            + 3;
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// タグの中の `name="value"` の並び。
fn attributes(tag: &str) -> Attrs {
    let mut attrs = Attrs::new();
    let mut rest = tag;
    while let Some(eq) = rest.find("=\"") {
        let name = rest[..eq].trim().to_string();
        let start = eq + 2;
        let end = rest[start..].find('"').expect("a value that does not end") + start;
        attrs.insert(name, unescape(&rest[start..end]));
        rest = &rest[end + 1..];
    }
    attrs
}

/// `xml` の中の `tag` の要素 (開きタグか空要素タグ) の属性。属性の値に `>` は無い (wxs では `&gt;` と書く)。
fn elements(xml: &str, tag: &str) -> Vec<Attrs> {
    let open = format!("<{tag}");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        // `<Custom` に `<CustomAction` を数えない
        if after.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') {
            let end = after.find('>').expect("a tag that does not end");
            out.push(attributes(after[..end].trim_end_matches('/')));
        }
        rest = after;
    }
    out
}

/// ただ 1 つの `tag` の要素。
fn one(xml: &str, tag: &str) -> Attrs {
    let mut found = elements(xml, tag);
    assert_eq!(found.len(), 1, "one <{tag}>");
    found.remove(0)
}

/// `<{tag} Id="{id}"` から、次の `</{tag}>` まで。
fn block<'a>(xml: &'a str, tag: &str, id: &str) -> &'a str {
    let start = xml
        .find(&format!(r#"<{tag} Id="{id}""#))
        .unwrap_or_else(|| panic!("no <{tag} Id=\"{id}\">"));
    let end = xml[start..]
        .find(&format!("</{tag}>"))
        .unwrap_or_else(|| panic!("<{tag} Id=\"{id}\"> does not end"))
        + start;
    &xml[start..end]
}

/// 部品 (feature) が、子の部品より前に名指しする component。
fn feature_components(xml: &str, id: &str) -> Vec<String> {
    let start = xml
        .find(&format!(r#"<Feature Id="{id}""#))
        .unwrap_or_else(|| panic!("no feature {id}"));
    let body = &xml[start + 1..];
    let end = [body.find("<Feature "), body.find("</Feature>")]
        .into_iter()
        .flatten()
        .min()
        .expect("a feature that does not end");
    elements(&body[..end], "ComponentRef")
        .into_iter()
        .map(|c| c["Id"].clone())
        .collect()
}

fn properties(xml: &str) -> BTreeMap<String, String> {
    elements(xml, "Property")
        .into_iter()
        .filter_map(|p| Some((p["Id"].clone(), p.get("Value")?.clone())))
        .collect()
}

fn is_guid(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    parts.iter().map(|p| p.len()).eq([8, 4, 4, 4, 12])
        && parts
            .iter()
            .all(|p| p.chars().all(|c| c.is_ascii_hexdigit()))
}

#[test]
fn product_identity() {
    let xml = source();
    let product = one(&xml, "Product");
    assert_eq!(product["Id"], "*", "a new ProductCode for each build");
    assert_eq!(
        product["UpgradeCode"], UPGRADE_CODE,
        "the UpgradeCode never changes"
    );
    assert_eq!(product["Version"], "$(var.ProductVersion)");
    assert_eq!(product["Name"], DISPLAY_NAME);
    assert_eq!(product["Manufacturer"], "pollenjp");
    assert_eq!(product["Language"], "1033");
}

#[test]
fn product_icon() {
    let xml = source();
    let icon = one(&xml, "Icon");
    let id = &icon["Id"];
    assert_eq!(id, "LinkPickerIcon.ico");
    assert!(
        id.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.'),
        "WiX Icon/@Id must be a legal identifier: {id}"
    );
    assert_eq!(icon["SourceFile"], "$(var.IconFile)");
    assert_eq!(properties(&xml)["ARPPRODUCTICON"], *id);
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/icon.ico")
            .is_file(),
        "assets/icon.ico must exist for the exe and MSI"
    );
}

#[test]
fn per_user_package_and_upgrades() {
    let xml = source();
    assert_eq!(one(&xml, "Package")["InstallScope"], "perUser");
    assert!(
        !properties(&xml).contains_key("ALLUSERS"),
        "no ALLUSERS: per-user, without administrator rights"
    );
    let upgrade = one(&xml, "MajorUpgrade");
    assert_eq!(upgrade["AllowSameVersionUpgrades"], "yes");
    assert_eq!(upgrade["Schedule"], "afterInstallInitialize");
    assert!(upgrade.contains_key("DowngradeErrorMessage"));
    assert_eq!(one(&xml, "MediaTemplate")["EmbedCab"], "yes");
    assert_eq!(one(&xml, "UIRef")["Id"], "WixUI_FeatureTree");
}

#[test]
fn only_the_user_s_registry_and_folders() {
    // runner は管理者で流れるので、msiexec の試験ではマシン全体への書き込みに気づけない。ここで形を見る
    let xml = source();
    for tag in ["RegistryValue", "RemoveRegistryKey", "RegistrySearch"] {
        for element in elements(&xml, tag) {
            assert_eq!(element["Root"], "HKCU", "<{tag}> {element:?}");
        }
    }
    for element in elements(&xml, "RemoveRegistryKey") {
        assert!(
            !element["Key"].eq_ignore_ascii_case(RUN_KEY),
            "must never remove the entire HKCU\\...\\Run key: {element:?}"
        );
    }
    let allowed = BTreeSet::from([
        "TARGETDIR",
        "LocalAppDataFolder",
        "ProgramsFolder",
        "INSTALLFOLDER",
        "ProgramMenuFolder",
        "DesktopFolder",
    ]);
    for directory in elements(&xml, "Directory") {
        assert!(
            allowed.contains(directory["Id"].as_str()),
            "a folder outside the user's profile: {directory:?}"
        );
    }
}

#[test]
fn features_and_levels() {
    let xml = source();
    let want = [
        ("Core", "1", "CoreComp"),
        ("Registration", "1", "RegistrationComp"),
        ("StartMenuShortcut", "1", "StartMenuShortcutComp"),
        ("DesktopShortcut", "1000", "DesktopShortcutComp"),
        ("UserPath", "1000", "UserPathComp"),
    ];
    let features = elements(&xml, "Feature");
    let ids: Vec<&str> = features.iter().map(|f| f["Id"].as_str()).collect();
    assert_eq!(ids, want.map(|w| w.0));
    for (feature, (id, level, component)) in features.iter().zip(want) {
        assert_eq!(feature["Level"], level, "{id}");
        assert_eq!(feature["AllowAdvertise"], "no", "{id}");
        assert_eq!(feature_components(&xml, id), [component], "{id}");
    }
    assert_eq!(features[0]["Absent"], "disallow");
    assert_eq!(features[0]["ConfigurableDirectory"], "INSTALLFOLDER");
    assert_eq!(properties(&xml)["INSTALLLEVEL"], "100");
}

#[test]
fn registration_matches_install() {
    let xml = source();
    let component = block(&xml, "Component", "RegistrationComp");
    let got: Vec<(String, String, String)> = elements(component, "RegistryValue")
        .into_iter()
        .filter(|v| v.get("KeyPath").map(String::as_str) != Some("yes"))
        .map(|v| {
            assert_eq!(v["Root"], "HKCU");
            assert_eq!(v["Type"], "string");
            let name = v.get("Name").cloned().unwrap_or_default();
            (v["Key"].clone(), name, v["Value"].clone())
        })
        .collect();
    let want: Vec<(String, String, String)> = registration(EXE)
        .unwrap()
        .into_iter()
        .map(|v| (v.key, v.name, v.data))
        .collect();
    assert_eq!(got.len(), want.len(), "{got:#?}");
    assert_eq!(
        got.into_iter().collect::<BTreeSet<_>>(),
        want.into_iter().collect::<BTreeSet<_>>()
    );
    let removed: BTreeSet<String> = elements(component, "RemoveRegistryKey")
        .into_iter()
        .map(|k| {
            assert_eq!(k["Root"], "HKCU");
            assert_eq!(k["Action"], "removeOnUninstall");
            k["Key"].clone()
        })
        .collect();
    assert_eq!(
        removed,
        BTreeSet::from([CLIENT_KEY.to_string(), CLASS_KEY.to_string()])
    );
}

#[test]
fn shortcuts_match_the_app() {
    let xml = source();
    for (component, folder) in [
        ("StartMenuShortcutComp", "ProgramMenuFolder"),
        ("DesktopShortcutComp", "DesktopFolder"),
    ] {
        assert!(
            block(&xml, "DirectoryRef", folder)
                .contains(&format!(r#"<Component Id="{component}""#)),
            "{component} in {folder}"
        );
        let link = one(block(&xml, "Component", component), "Shortcut");
        assert_eq!(format!("{}.lnk", link["Name"]), shortcut::NAME);
        assert_eq!(link["Target"], EXE);
        assert_eq!(link["Arguments"], shortcut::ARGS);
        assert_eq!(link["Description"], shortcut::DESCRIPTION);
        assert_eq!(link["WorkingDirectory"], "INSTALLFOLDER");
        assert_eq!(link["Advertise"], "no");
        assert!(
            !link.contains_key("Show"),
            "shown normally, as link-picker places it"
        );
    }
}

#[test]
fn key_paths_are_markers() {
    let xml = source();
    let components = elements(&xml, "Component");
    assert_eq!(components.len(), 5);
    let mut guids = BTreeSet::new();
    for component in &components {
        let id = &component["Id"];
        let guid = component["Guid"].to_uppercase();
        assert!(is_guid(&guid), "{id}: {guid}");
        assert_ne!(guid, UPGRADE_CODE, "{id}");
        assert!(guids.insert(guid), "{id}: its GUID is another component's");
        let body = block(&xml, "Component", id);
        let keys: Vec<Attrs> = elements(body, "RegistryValue")
            .into_iter()
            .filter(|v| v.get("KeyPath").map(String::as_str) == Some("yes"))
            .collect();
        assert_eq!(keys.len(), 1, "{id}: one value under HKCU as its KeyPath");
        assert_eq!(keys[0]["Root"], "HKCU", "{id}");
        assert_eq!(keys[0]["Key"], MSI_KEY, "{id}");
        let want = match id.as_str() {
            "CoreComp" => (MSI_INSTALL_DIR, "string", "[INSTALLFOLDER]"),
            "RegistrationComp" => ("Registration", "integer", "1"),
            "StartMenuShortcutComp" => ("StartMenuShortcut", "integer", "1"),
            "DesktopShortcutComp" => ("DesktopShortcut", "integer", "1"),
            "UserPathComp" => ("UserPath", "integer", "1"),
            other => panic!("a component this test does not know: {other}"),
        };
        assert_eq!(
            (
                keys[0]["Name"].as_str(),
                keys[0]["Type"].as_str(),
                keys[0]["Value"].as_str()
            ),
            want,
            "{id}"
        );
        assert!(
            elements(body, "File").iter().all(|f| f["KeyPath"] == "no"),
            "{id}: no file is a KeyPath"
        );
    }
    // 版の resource の無い exe に File の表の版を書き、前からある版の無い写し (install の) をいつも上書きする
    let exe = elements(block(&xml, "Component", "CoreComp"), "File")
        .into_iter()
        .find(|f| f["Id"] == "LinkPickerExe")
        .expect("the exe");
    assert_eq!(exe["DefaultVersion"], "$(var.ProductVersion).0");
    assert_eq!(
        exe["DefaultLanguage"], "1033",
        "ICE60: a versioned file has a language"
    );
    // 印のキーは MSI を外すときに消え、覚えた置き場所は同じ値から読む
    let removed = one(block(&xml, "Component", "CoreComp"), "RemoveRegistryKey");
    assert_eq!(
        (removed["Key"].as_str(), removed["Action"].as_str()),
        (MSI_KEY, "removeOnUninstall")
    );
    let search = one(&xml, "RegistrySearch");
    assert_eq!(
        (
            search["Root"].as_str(),
            search["Key"].as_str(),
            search["Name"].as_str()
        ),
        ("HKCU", MSI_KEY, MSI_INSTALL_DIR)
    );
}

#[test]
fn only_property_custom_actions() {
    let xml = source();
    let allowed: BTreeSet<&str> = BTreeSet::from(["Id", "Property", "Value", "Execute"]);
    let actions = elements(&xml, "CustomAction");
    let ids: Vec<&str> = actions.iter().map(|a| a["Id"].as_str()).collect();
    assert_eq!(
        ids,
        [
            "SaveCmdLineInstallFolder",
            "RestoreRememberedInstallFolder",
            "RestoreCmdLineInstallFolder"
        ]
    );
    for action in &actions {
        for name in action.keys() {
            assert!(
                allowed.contains(name.as_str()),
                "{}: {name} (only actions that set a property, no code)",
                action["Id"]
            );
        }
    }
    assert!(elements(&xml, "Binary").is_empty(), "no binary to run");
    for custom in elements(&xml, "Custom") {
        assert!(ids.contains(&custom["Action"].as_str()), "{custom:?}");
    }
}

#[test]
fn path_entry() {
    let xml = source();
    let entry = one(&xml, "Environment");
    for (name, value) in [
        ("Name", "PATH"),
        ("Value", "[INSTALLFOLDER]"),
        ("Part", "last"),
        ("Action", "set"),
        ("System", "no"),
        ("Permanent", "no"),
    ] {
        assert_eq!(entry[name], value, "{name}");
    }
    assert!(block(&xml, "Component", "UserPathComp").contains("<Environment "));
}

#[test]
fn files_match_the_zip_script() {
    let xml = source();
    let files: Vec<String> = elements(block(&xml, "Component", "CoreComp"), "File")
        .into_iter()
        .map(|f| {
            f["Source"]
                .strip_prefix(r"$(var.StageDir)\")
                .expect("a file of the opened zip")
                .to_string()
        })
        .collect();
    let line = DIST_SOURCE
        .lines()
        .find(|l| l.trim_start().starts_with("var DistFiles = []string{"))
        .expect("DistFiles in internal/windowsdist/dist.go");
    let mut want = vec!["link-picker.exe".to_string()];
    want.extend(line.split('"').skip(1).step_by(2).map(str::to_string));
    assert_eq!(files, want);
    assert_eq!(elements(&xml, "File").len(), files.len());
}

#[test]
fn exit_text_and_well_formed() {
    let xml = source();
    let text = &properties(&xml)["WIXUI_EXITDIALOGOPTIONALTEXT"];
    assert!(text.contains("Default apps"), "{text}");
    assert!(text.contains("Start menu"), "{text}");
    // MSI の code page は 1252: MSI に入る字は ASCII だけ (コメントの外)
    assert!(xml.is_ascii(), "non-ASCII text outside the comments");
    // XML のコメントの中に `--` は書けない
    let mut rest = WXS;
    while let Some(start) = rest.find("<!--") {
        let body = &rest[start + 4..];
        let end = body.find("-->").expect("a comment that does not end");
        assert!(
            !body[..end].contains("--"),
            "`--` in a comment: {}",
            &body[..end]
        );
        rest = &body[end + 3..];
    }
}

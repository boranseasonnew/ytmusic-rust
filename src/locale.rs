use serde_json::Value;

fn normalize(raw: &str) -> String {
    let code = raw
        .split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if code.len() == 2 && code.bytes().all(|v| v.is_ascii_lowercase()) {
        code
    } else {
        "en".into()
    }
}

pub fn device() -> String {
    normalize(&sys_locale::get_locale().unwrap_or_default())
}

pub fn strings(code: &str) -> Value {
    let mut data: Value =
        serde_json::from_str(include_str!("../ui/locales.json")).expect("locales");
    if data[code].is_object() {
        data[code].take()
    } else {
        data["en"].take()
    }
}
#[test]
fn locale_selection() {
    assert_eq!(normalize("tr-TR"), "tr");
    assert_eq!(normalize("EN_us"), "en");
    assert_eq!(strings("tr")["patches"], "Yamalar");
    assert_eq!(strings("ar")["patches"], "Patches");
    assert_eq!(strings("zz")["patches"], "Patches");
}

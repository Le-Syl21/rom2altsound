//! The listening page: an `index.html` in each ROM folder that plays every extracted
//! sound from disk (file://, no server), with what `manifest.json` says about it; and, for
//! a batch, an `index.html` at the output root linking each ROM's page.
//!
//! The page is `listen.html` (inline CSS and JS, no external resource) with the data
//! spliced in as JSON in a `<script type="application/json">`: a page opened from disk
//! cannot fetch `manifest.json`. Every `<` of the JSON is written `<`, so nothing in
//! the data (a sound name, a path) can close the script element.
//!
//! The page loads nothing from elsewhere. Its one network call is "Send names", which the
//! user confirms: a PUT of the names.csv to [`NAMES_DROP`], for the shared naming of sounds.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The page's file name, in each ROM folder and at a batch's root.
pub const PAGE: &str = "index.html";
const TEMPLATE: &str = include_str!("listen.html");
/// Marks our pages: a batch index replaces an `index.html` at the root only if it has it.
const MARKER: &str = r#"<meta name="generator" content="rom2altsound">"#;
const DATA_SLOT: &str = "/*DATA*/";
const TITLE_SLOT: &str = "<!--TITLE-->";
/// The public, write-only Nextcloud drop where "Send names" puts a names.csv, at
/// `sound_dat/<rom>/<sound_rom_id>/<YYYY-MM-DD>_<hh-mm-ss>.csv` (UTC). Nobody can list or
/// read it back from there; a file of the same name is kept as "name (2).csv".
pub const NAMES_DROP: &str =
    "https://nextcloud.syl21.org/public.php/dav/files/MLWYGCsA3gN8AoY/sound_dat/";

/// The folder URL (ending in `/`) "Send names" puts this ROM's names.csv in, or `None`
/// without a sound ROM id: names belong to a sound ROM, they are filed under its id.
fn names_upload(rom: Option<&str>, sound_rom_id: Option<&str>) -> Option<String> {
    let rom = rom.filter(|r| !r.is_empty())?;
    let id = sound_rom_id.filter(|i| !i.is_empty())?;
    Some(format!(
        "{NAMES_DROP}{}/{}/",
        path_segment(rom),
        path_segment(id)
    ))
}

/// Percent-encodes everything but RFC 3986's unreserved characters.
fn path_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Writes `<out_dir>/index.html` from `<out_dir>/manifest.json`; returns its path.
pub fn write_page(out_dir: &Path) -> Result<PathBuf, String> {
    let mpath = out_dir.join("manifest.json");
    let text = std::fs::read_to_string(&mpath).map_err(|e| format!("{}: {e}", mpath.display()))?;
    let mut m: Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", mpath.display()))?;
    if m["sound_rom_id"].is_null()
        && let Some(id) = m["rom"].as_str().and_then(crate::names::sound_rom_id_of)
    {
        // A pack from before the manifest carried it: from PinMAME's table, for the names
        // the page exports.
        m["sound_rom_id"] = json!(id);
    }
    let mut data = page_data(&m, |f| out_dir.join(f).is_file());
    add_replacements(&mut data, &m, out_dir)?;
    let rom = m["rom"].as_str().unwrap_or("rom");
    let path = out_dir.join(PAGE);
    std::fs::write(&path, render(&format!("{rom}: sounds"), &data))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// `rom2altsound page <folder>...`: writes the page again in existing ROM folders (from
/// their `manifest.json`), then the index of their parent folder.
pub fn page_cli(dirs: Vec<String>) {
    let mut roots = Vec::new();
    for d in &dirs {
        let dir = Path::new(d);
        match write_page(dir) {
            Ok(p) => println!("{}", p.display()),
            Err(e) => eprintln!("{d}: {e}"),
        }
        let root = std::path::absolute(dir)
            .ok()
            .and_then(|a| a.parent().map(Path::to_path_buf));
        if let Some(r) = root
            && !roots.contains(&r)
        {
            roots.push(r);
        }
    }
    for r in roots {
        if let Ok(Some(p)) = write_index(&r) {
            println!("{}", p.display());
        }
    }
}

/// Writes `<root>/index.html` linking every ROM folder under `root` that has a page of
/// ours, when there are at least two; never replaces an `index.html` we did not write.
/// Returns its path when written.
pub fn write_index(root: &Path) -> Result<Option<PathBuf>, String> {
    let path = root.join(PAGE);
    if let Ok(old) = std::fs::read_to_string(&path)
        && !old.contains(MARKER)
    {
        return Ok(None);
    }
    let mut roms = Vec::new();
    let entries = std::fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))?;
    for e in entries.flatten() {
        let dir = e.path();
        let ours = std::fs::read_to_string(dir.join(PAGE)).is_ok_and(|t| t.contains(MARKER));
        let m: Option<Value> = std::fs::read_to_string(dir.join("manifest.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok());
        if let (true, Some(m), Some(name)) = (ours, m, dir.file_name()) {
            let name = name.to_string_lossy();
            roms.push(json!({
                "dir": name,
                "page": format!("{name}/{PAGE}"),
                "rom": m["rom"],
                "boards": m["boards"],
                "written": m["counts"]["written"],
                "loops": m["counts"]["loops"],
                "lufs": m["loudness"]["all"]["lufs"],
                "factory_offset_db": m["factory_offset_db"],
            }));
        }
    }
    if roms.len() < 2 {
        return Ok(None);
    }
    roms.sort_by(|a, b| a["dir"].as_str().cmp(&b["dir"].as_str()));
    let data = json!({ "version": env!("CARGO_PKG_VERSION"), "roms": roms });
    std::fs::write(&path, render("rom2altsound packs", &data))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(path))
}

/// The template with the title and the data in.
fn render(title: &str, data: &Value) -> String {
    TEMPLATE
        .replacen(TITLE_SLOT, &escape_html(title), 1)
        .replacen(DATA_SLOT, &script_json(data), 1)
}

/// JSON that is safe inside a `<script>` element: `<` only appears inside strings in
/// JSON, where `<` reads back the same.
fn script_json(v: &Value) -> String {
    serde_json::to_string(v).unwrap().replace('<', "\\u003c")
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// What the page shows, from the manifest; `exists` says whether a file of the ROM folder
/// is there (only files on disk get a play button).
fn page_data(m: &Value, exists: impl Fn(&str) -> bool) -> Value {
    let rate = m["sample_rate"].as_f64().unwrap_or(44100.0);
    let sounds: Vec<Value> = m["sounds"]
        .as_array()
        .map(|list| list.iter().map(|s| sound(s, rate, &exists)).collect())
        .unwrap_or_default();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "rom": m["rom"],
        "parent": m["parent"],
        "sound_rom_id": m["sound_rom_id"],
        "names_upload": names_upload(m["rom"].as_str(), m["sound_rom_id"].as_str()),
        "boards": m["boards"],
        "mode": m["mode"],
        "volume": volume_line(m),
        "levels_note": m["levels_note"],
        "borrowed": m["sound_rom_borrowed"]["note"],
        "lufs": m["loudness"]["all"]["lufs"],
        "sample_rate": rate,
        "counts": m["counts"],
        "sounds": sounds,
    })
}

/// What the page needs to replace sounds: the record (`replacements.csv`), and for each
/// sound the ROM's file its rows play and the ids of those rows (its copies under other
/// ids included), from altsound.csv (or g-sound.csv).
fn add_replacements(data: &mut Value, m: &Value, dir: &Path) -> Result<(), String> {
    use crate::replace;
    let entries = replace::load(dir)?;
    let factory = replace::factory_files(m);
    let csv = [crate::altsound::ALTSOUND_CSV, crate::altsound::GSOUND_CSV]
        .iter()
        .find_map(|n| std::fs::read_to_string(dir.join(n)).ok())
        .unwrap_or_default();
    let mut rows = replace::rows_of(&csv, &factory);
    // A sound with every line off has no row in the CSV any more.
    for (o, saved) in crate::lines::saved_rows(dir, &factory) {
        let v = rows.entry(o).or_default();
        for r in saved {
            if !v.contains(&r) {
                v.push(r);
            }
        }
        v.sort_unstable();
    }
    for s in data["sounds"].as_array_mut().into_iter().flatten() {
        let Some(id) = s["id"].as_str().and_then(crate::altsound::parse_id) else {
            continue;
        };
        if let (Some(f), Some(r)) = (factory.get(&id), rows.get(&id)) {
            s["factory_file"] = json!(f);
            s["rows"] = json!(r.iter().map(|i| format!("0x{i:04X}")).collect::<Vec<_>>());
        }
    }
    data["replacements"] = json!(
        entries
            .iter()
            .map(|e| json!({
                "id": format!("0x{:04X}", e.id),
                "fname": e.fname,
                "gain": e.gain,
                "source": e.source,
                "lufs": e.lufs,
                "offset": e.offset,
            }))
            .collect::<Vec<_>>()
    );
    let lines = crate::lines::load(dir)?;
    data["lines"] = json!(
        lines
            .iter()
            .map(|(id, s)| json!({
                "id": format!("0x{id:04X}"),
                "base_off": s.base_off,
                "extras": s.extras.iter().map(|e| json!({
                    "fname": e.fname, "gain": e.gain, "source": e.source, "on": e.on,
                })).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>()
    );
    data["lines_file"] = json!(crate::lines::FILE);
    data["replace_dir"] = json!(replace::DIR);
    data["replace_file"] = json!(replace::FILE);
    data["replace_exts"] = json!(replace::EXTENSIONS);
    Ok(())
}

/// "Recorded at ...; reference volume ...; factory offset ... dB", from the manifest's
/// volume fields (factory or reference mode).
fn volume_line(m: &Value) -> Value {
    let factory_mode = m["volume_mode"].as_str() == Some("factory");
    let reference = m["reference_volume"].as_str().map(str::to_owned);
    let fo = &m["factory_offset"];
    let mut factory: Vec<String> = fo["boards"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b["factory_volume"].as_str().map(str::to_owned))
        .collect();
    if let Some(f) = fo["factory_volume"].as_str() {
        factory.push(f.to_owned());
    }
    let factory = (!factory.is_empty()).then(|| factory.join(", "));
    let sam = m["boards"][0]
        .as_str()
        .is_some_and(|b| b.starts_with("SAM"));
    let recorded = if factory_mode {
        // "factory 55AA6798 (from reference 55AAEF10, -22.44 dB)" (SAM: "factory E8 E8").
        match m["volume_init"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| factory.as_ref().map(|f| format!("factory {f}")))
        {
            Some(f) => format!(
                "the factory volume {}",
                f.strip_prefix("factory ").unwrap_or(&f)
            ),
            None => "the factory volume (the boards' own level)".into(),
        }
    } else {
        let r = reference
            .clone()
            .or_else(|| m["volume_init"].as_str().map(str::to_owned))
            .or_else(|| sam.then(|| "full scale (DAC at FF)".to_owned()))
            .or_else(|| {
                m["spike1"]
                    .is_object()
                    .then(|| "full scale (volume at 128/128)".to_owned())
            });
        match r {
            Some(r) => format!("the reference volume {r}"),
            None => "the boards' own level".into(),
        }
    };
    json!({
        "recorded": recorded,
        "reference": if factory_mode { reference } else { None },
        "factory": if factory_mode { None } else { factory },
        "offset_db": m["factory_offset_db"],
    })
}

fn sound(s: &Value, rate: f64, exists: &impl Fn(&str) -> bool) -> Value {
    let rate = s["sample_rate"].as_f64().unwrap_or(rate);
    let lp = &s["loop"];
    let pack = &s["pack"];
    // Every file of this sound that is on disk: the recording, the loop body, the
    // extended file, and the file the pack plays (a merged twin's original).
    let mut files: Vec<(&str, String)> = Vec::new();
    let mut add = |label: &'static str, f: &Value| {
        if let Some(f) = f.as_str()
            && !files.iter().any(|(_, g)| g == f)
            && exists(f)
        {
            files.push((label, f.to_owned()));
        }
    };
    add("play", &s["file"]);
    add("loop", &lp["loop_file"]);
    add("extended", &lp["extended_file"]);
    if let Some(f) = s["file"].as_str() {
        add("extended", &json!(crate::altsound::extended_name(f)));
    }
    add("pack", &pack["file"]);
    let played = pack["file"].as_str();
    let files: Vec<Value> = files
        .into_iter()
        .map(|(label, path)| {
            let pack = played == Some(path.as_str());
            json!({ "label": label, "path": path, "pack": pack })
        })
        .collect();

    let mut flags = Vec::new();
    if s["clipped_samples"].as_u64().unwrap_or(0) > 0 {
        flags.push(format!("clipped ({})", s["clipped_samples"]));
    }
    if s["blip"].as_bool() == Some(true) {
        flags.push("blip".into());
    }
    if s["ended_by"] == "no_sound" {
        flags.push("silent".into());
    }
    if s["clean_start"].as_bool() == Some(false) {
        flags.push("not clean".into());
    }
    if s["ignores_master_volume"].as_bool() == Some(true) {
        flags.push("ignores master volume".into());
    }
    if s["ended_by"] == "max" {
        flags.push("cut at max".into());
    }
    if s.get("loop_unresolved").is_some() {
        flags.push("loop unresolved".into());
    }

    let lp_out = lp.is_object().then(|| {
        json!({
            "method": lp["method"],
            "period_secs": lp["period_secs"],
            "intro_secs": lp["intro_samples"].as_f64().map(|n| (n / rate * 1000.0).round() / 1000.0),
            "confidence": lp["confidence"],
        })
    });
    let pack_out = pack.is_object().then(|| {
        json!({
            "channel": pack["channel"],
            "type": pack["gsound_type"],
            "duck": pack["duck"],
            "stop": pack["stop"],
            "kind": pack["file_kind"],
            "reason": pack["file_reason"],
            "calls": pack["calls"],
        })
    });
    json!({
        "id": s["id"],
        "name": s["name"],
        "dat_name": s["sounds_dat_name"],
        "board": s["board"],
        "duration": s["duration"],
        "lufs": s["lufs"],
        "level_lufs": s["level_lufs"],
        "true_peak": s["true_peak_dbtp"],
        "peak": s["peak_dbfs"],
        "ended_by": s["ended_by"],
        "files": files,
        "loop": lp_out,
        "loop_unresolved": s["loop_unresolved"],
        "pack": pack_out,
        "dcs_channel": s["dcs"]["channel"],
        "chip": s["mix"]["chip"],
        "twin_of": s["twin_of"],
        "ced": s["ced"],
        "flags": flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> Value {
        json!({
            "rom": "test_l1",
            "sound_rom_id": "0123abcd",
            "boards": ["DCS"],
            "sample_rate": 44100,
            "reference_volume": "55AAEF10",
            "factory_offset_db": -22.45,
            "factory_offset": { "boards": [{ "factory_volume": "55AA6798" }] },
            "sounds": [
                {
                    "id": "0x0001", "name": "Music: </script><script>alert(1)</script> <!--",
                    "sounds_dat_name": "Music: Theme",
                    "file": "0x0001-test_l1.wav", "duration": 4.6, "lufs": -24.2,
                    "true_peak_dbtp": -10.0, "peak_dbfs": -10.0, "ended_by": "loop",
                    "clipped_samples": 3, "blip": false,
                    "loop": { "method": "dcs-catalog", "period_secs": 4.0, "intro_samples": 44100,
                              "loop_file": "0x0001-test_l1-loop.wav" },
                    "pack": { "channel": 0, "gsound_type": "music", "duck": 100, "stop": 0,
                              "file": "0x0001-test_l1-loop.wav" },
                    "dcs": { "channel": 0 }
                },
                { "id": "0x0002", "name": "", "file": null, "ended_by": "no_sound", "blip": false,
                  "twin_of": "0x0001" }
            ]
        })
    }

    #[test]
    fn page_embeds_escaped_json() {
        let data = page_data(&manifest(), |f| {
            ["0x0001-test_l1.wav", "0x0001-test_l1-loop.wav"].contains(&f)
        });
        let html = render("test_l1: sounds", &data);
        // The data sits in one script element that nothing in it can close.
        let open = r#"<script type="application/json" id="data">"#;
        let start = html.find(open).expect("data element") + open.len();
        let end = start + html[start..].find("</script>").expect("closed");
        let inner = &html[start..end];
        assert!(!inner.contains('<'), "raw < in the data: {inner}");
        let back: Value = serde_json::from_str(inner).unwrap();
        assert_eq!(back, data);
        assert_eq!(back["sounds"][0]["files"][0]["path"], "0x0001-test_l1.wav");
        assert_eq!(back["sounds"][0]["files"][1]["label"], "loop");
        assert_eq!(back["sounds"][0]["files"][1]["pack"], true);
        assert_eq!(back["sounds"][0]["files"][0]["pack"], false);
        assert_eq!(back["sounds"][0]["files"].as_array().unwrap().len(), 2);
        assert_eq!(back["sounds"][0]["loop"]["intro_secs"], 1.0);
        assert_eq!(back["sounds"][0]["flags"][0], "clipped (3)");
        assert_eq!(back["sounds"][1]["flags"][0], "silent");
        assert_eq!(back["volume"]["factory"], "55AA6798");
        assert_eq!(back["sound_rom_id"], "0123abcd");
        assert_eq!(back["sounds"][0]["dat_name"], "Music: Theme");
        assert!(back["sounds"][1]["dat_name"].is_null());
        // Well formed enough: one of each, slots filled, every script closed.
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("<title>test_l1: sounds</title>"));
        assert!(!html.contains(DATA_SLOT) && !html.contains(TITLE_SLOT));
        assert!(html.contains(MARKER));
        assert_eq!(
            html.matches("<script").count(),
            html.matches("</script>").count()
        );
        for tag in [
            "<html", "</html>", "<head>", "</head>", "<body>", "</body>", "<style>",
        ] {
            assert_eq!(html.matches(tag).count(), 1, "{tag}");
        }
        // Offline: nothing loaded from elsewhere. The one URL is the drop of names, in the
        // data, and the one request is Send names' PUT, after a confirmation that says CC0.
        assert!(!TEMPLATE.contains("http://") && !TEMPLATE.contains("https://"));
        assert_eq!(html.matches("https://").count(), 1);
        assert!(!html.contains("http://"));
        assert_eq!(
            back["names_upload"],
            format!("{NAMES_DROP}test_l1/0123abcd/")
        );
        assert_eq!(TEMPLATE.matches("fetch(").count(), 1);
        assert!(!html.contains("XMLHttpRequest"));
        let send = &TEMPLATE[TEMPLATE.find("function sendNames()").expect("sendNames")..];
        let (c, f) = (send.find("confirm(").unwrap(), send.find("fetch(").unwrap());
        assert!(c < f, "the confirmation comes first");
        assert!(send[c..f].contains("CC0 (public domain)"));
        assert!(send[c..f].contains("Nothing else is sent"));
        assert!(send[f..].contains(r#"method: "PUT", body: csv.text"#));
        // Export and Send write the same names.csv.
        assert_eq!(TEMPLATE.matches("namesCsv()").count(), 3);
        // A/B: the compare folder field; every storage access guarded.
        assert!(html.contains(r#"id="cmp""#));
        // The table: sortable headers, names kept per ROM, exported as names.csv.
        assert!(html.contains(r#"<tbody id="list">"#) && html.contains("aria-sort"));
        assert!(
            html.contains("\"rom2altsound.names.\"") && html.contains("\"rom2altsound.sort.\"")
        );
        assert!(html.contains(r#"a.download = "names.csv""#));
        assert!(!html.contains(r#"id="sort""#), "the sort select is gone");
        assert!(
            html.lines()
                .filter(|l| l.contains("localStorage."))
                .all(|l| l.contains("try {"))
        );
    }

    #[test]
    fn volume_line_factory_mode() {
        let m = json!({
            "boards": ["DCS"],
            "volume_mode": "factory",
            "volume_init": "factory 55AA6798 (from reference 55AAEF10, -22.44 dB)",
            "reference_volume": "55AAEF10",
            "factory_offset_db": -22.4,
            "factory_offset": { "boards": [{ "factory_volume": "55AA6798" }] },
        });
        let v = volume_line(&m);
        assert_eq!(
            v["recorded"],
            "the factory volume 55AA6798 (from reference 55AAEF10, -22.44 dB)"
        );
        assert_eq!(v["reference"], "55AAEF10");
        assert!(v["factory"].is_null());
        let r = volume_line(&manifest());
        assert_eq!(r["recorded"], "the reference volume 55AAEF10");
    }

    #[test]
    fn names_upload_needs_a_sound_rom_id() {
        assert_eq!(
            names_upload(Some("taf_l5"), Some("a1b2c3")).unwrap(),
            format!("{NAMES_DROP}taf_l5/a1b2c3/")
        );
        assert_eq!(
            names_upload(Some("a b/c"), Some("x")).unwrap(),
            format!("{NAMES_DROP}a%20b%2Fc/x/")
        );
        assert!(names_upload(Some("taf_l5"), None).is_none());
        assert!(names_upload(Some("taf_l5"), Some("")).is_none());
        assert!(names_upload(None, Some("a1b2c3")).is_none());
        let mut m = manifest();
        m["sound_rom_id"] = Value::Null;
        assert!(page_data(&m, |_| false)["names_upload"].is_null());
    }

    #[test]
    fn only_files_on_disk_get_a_button() {
        let data = page_data(&manifest(), |f| f == "0x0001-test_l1.wav");
        let files = data["sounds"][0]["files"].as_array().unwrap();
        assert_eq!(files.len(), 1);
        assert!(data["sounds"][1]["files"].as_array().unwrap().is_empty());
    }
}

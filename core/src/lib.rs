pub mod busload;
pub mod cantp;
pub mod dbc;
pub mod log;
pub mod project;

fn find_testdata_dir() -> std::path::PathBuf {
    let mut bases = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            bases.push(dir.to_path_buf());
        }
    }
    for base in &bases {
        for dir in base.ancestors() {
            let cand = dir.join("testdata");
            if cand.is_dir() {
                return cand;
            }
        }
    }
    std::path::PathBuf::from("testdata")
}

fn find_test_dbc(dir: &std::path::Path) -> std::path::PathBuf {
    std::fs::read_dir(dir)
        .ok()
        .and_then(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.extension()
                        .and_then(|s| s.to_str())
                        .map(|ext| ext.eq_ignore_ascii_case("dbc"))
                        .unwrap_or(false)
                })
                .min()
        })
        .unwrap_or_else(|| dir.join("sample.dbc"))
}

pub fn selftest() {
    let dir = find_testdata_dir();
    match project::Project::load(&dir.join("test.clp")) {
        Ok(p) => println!("project ok: {} buses={}", p.name, p.buses.len()),
        Err(e) => println!("project err: {e}"),
    }
    let dbc_path = find_test_dbc(&dir);
    match dbc::Database::load(&dbc_path) {
        Ok(db) => {
            println!("dbc ok: {} messages={}", db.name, db.messages.len());
            for (id, ext) in [(0x180u32, false), (0x34C, false)] {
                match db.message(id, ext) {
                    Some(m) => println!(
                        "  msg 0x{id:X} {} dlc={} signals={} comment_len={}",
                        m.name,
                        m.dlc,
                        m.signals.len(),
                        m.comment.len()
                    ),
                    None => println!("  msg 0x{id:X} NOT FOUND"),
                }
            }
            if let Some(msg) = db.message(0x180, false) {
                let sigs = db.decode_signals(msg, &[0xC0, 0, 0, 0x80, 0, 0, 1, 0]);
                for s in sigs {
                    println!(
                        "    {} raw={} value={} unit={} text={:?}",
                        s.name, s.raw, s.value, s.unit, s.text
                    );
                }
            }
            if let Some(msg) = db.message(0x34C, false) {
                let mut data = vec![0u8; 64];
                data[0] = 0x30;
                data[1] = 0x40;
                let sigs = db.decode_signals(msg, &data);
                for s in sigs.into_iter().take(4) {
                    println!("    fd {} raw={} value={} unit={}", s.name, s.raw, s.value, s.unit);
                }
            }
        }
        Err(e) => println!("dbc err: {e}"),
    }
    for name in ["sample.asc", "sample.blf", "sample.pcapng", "sample_eth.blf"] {
        match log::parse_file(&dir.join(name)) {
            Ok(parsed) => {
                println!(
                    "log {}: format={} frames={} warnings={:?} base_unix={:?}",
                    name,
                    parsed.format,
                    parsed.frames.len(),
                    parsed.warnings,
                    parsed.base_unix
                );
            }
            Err(e) => println!("log {} err: {e}", name),
        }
    }
}

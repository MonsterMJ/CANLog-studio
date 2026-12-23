pub mod busload;
pub mod cantp;
pub mod dbc;
pub mod log;
pub mod project;

pub fn selftest() {
    use std::path::Path;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata");
    match project::Project::load(&dir.join("test.clp")) {
        Ok(p) => println!("project ok: {} buses={}", p.name, p.buses.len()),
        Err(e) => println!("project err: {e}"),
    }
    match dbc::Database::load(&dir.join("ICAN.dbc")) {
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

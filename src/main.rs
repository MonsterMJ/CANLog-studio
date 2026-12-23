#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--selftest") {
        canlog_core::selftest();
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--convert") {
        let input = args.get(pos + 1).map(std::path::PathBuf::from);
        let output = args.get(pos + 2).map(std::path::PathBuf::from);
        let (Some(input), Some(output)) = (input, output) else {
            eprintln!("用法: canlog-studio --convert <输入> <输出> [--format=asc|blf|csv]");
            std::process::exit(2);
        };
        let fmt = args
            .iter()
            .find_map(|a| a.strip_prefix("--format="))
            .and_then(canlog_core::log::convert::ConvertFormat::from_name);
        match canlog_core::log::convert::convert_with_inferred_format(&input, &output, fmt) {
            Ok(rep) => {
                println!("{}", rep.summary());
                for w in rep.warnings.iter().take(20) {
                    println!("警告: {w}");
                }
                println!("输出: {}", rep.output.display());
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("转换失败: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Err(e) = canlog_ui::run(args) {
        eprintln!("启动失败: {e}");
    }
}

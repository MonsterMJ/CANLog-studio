mod app;

pub use app::App;
use eframe::egui;
use std::path::PathBuf;

pub fn run(cli_args: Vec<String>) -> Result<(), String> {
    let mut win_size = [1400.0f32, 900.0f32];
    for a in &cli_args {
        if let Some(v) = a.strip_prefix("--win-size=") {
            let mut it = v.split(['x', 'X']);
            if let (Some(w), Some(h)) = (it.next(), it.next()) {
                if let (Ok(w), Ok(h)) = (w.trim().parse::<f32>(), h.trim().parse::<f32>()) {
                    win_size = [w, h];
                }
            }
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(win_size)
            .with_min_inner_size([1000.0, 600.0])
            .with_title("CANLog Studio - CAN/ETH 日志分析"),
        ..Default::default()
    };
    let mut open_files: Vec<PathBuf> = Vec::new();
    let mut tab = String::new();
    let mut wins = String::new();
    let mut select = String::new();
    let mut row: Option<usize> = None;
    let mut cols = String::new();
    let mut filter = String::new();
    let mut move_bus = String::new();
    let mut mode = String::new();
    let mut sort = String::new();
    let mut jump = String::new();
    let mut gopt = String::new();
    let mut timefmt = String::new();
    let mut expand = String::new();
    let mut desktop = String::new();
    let mut theme = String::new();
    let mut layout = String::new();
    let mut layout_frame: u32 = 0;
    let mut debug_layout_menu = false;
    let mut shot: Option<PathBuf> = None;
    let mut add_traces: usize = 1;
    let mut add_graphics: usize = 1;
    let mut t_filters: [String; 3] = [String::new(), String::new(), String::new()];
    let mut g_selects: [String; 3] = [String::new(), String::new(), String::new()];
    let mut open_dialog = String::new();
    let mut close_desktop_idx: Option<usize> = None;
    for a in cli_args {
        if let Some(v) = a.strip_prefix("--tab=") {
            tab = v.to_string();
        } else if let Some(v) = a.strip_prefix("--wins=") {
            wins = v.to_string();
        } else if let Some(v) = a.strip_prefix("--select=") {
            select = v.to_string();
        } else if let Some(v) = a.strip_prefix("--row=") {
            row = v.parse().ok();
        } else if let Some(v) = a.strip_prefix("--cols=") {
            cols = v.to_string();
        } else if let Some(v) = a.strip_prefix("--colpreset=") {
            cols = format!("preset:{v}");
        } else if let Some(v) = a.strip_prefix("--filter=") {
            filter = v.to_string();
        } else if let Some(v) = a.strip_prefix("--move=") {
            move_bus = v.to_string();
        } else if let Some(v) = a.strip_prefix("--mode=") {
            mode = v.to_string();
        } else if let Some(v) = a.strip_prefix("--sort=") {
            sort = v.to_string();
        } else if let Some(v) = a.strip_prefix("--jump=") {
            jump = v.to_string();
        } else if let Some(v) = a.strip_prefix("--gopt=") {
            gopt = v.to_string();
        } else if let Some(v) = a.strip_prefix("--timefmt=") {
            timefmt = v.to_string();
        } else if let Some(v) = a.strip_prefix("--expand=") {
            expand = v.to_string();
        } else if let Some(v) = a.strip_prefix("--desktop=") {
            desktop = v.to_string();
        } else if let Some(v) = a.strip_prefix("--theme=") {
            theme = v.to_string();
        } else if let Some(v) = a.strip_prefix("--layout=") {
            layout = v.to_string();
        } else if let Some(v) = a.strip_prefix("--layout-frame=") {
            layout_frame = v.parse().unwrap_or(0);
        } else if a == "--debug-layout-menu" {
            debug_layout_menu = true;
        } else if let Some(v) = a.strip_prefix("--shot=") {
            shot = Some(PathBuf::from(v));
        } else if let Some(v) = a.strip_prefix("--add-traces=") {
            add_traces = v.parse().unwrap_or(1);
        } else if let Some(v) = a.strip_prefix("--add-graphics=") {
            add_graphics = v.parse().unwrap_or(1);
        } else if let Some(v) = a.strip_prefix("--t2-filter=") {
            t_filters[0] = v.to_string();
        } else if let Some(v) = a.strip_prefix("--t3-filter=") {
            t_filters[1] = v.to_string();
        } else if let Some(v) = a.strip_prefix("--t4-filter=") {
            t_filters[2] = v.to_string();
        } else if let Some(v) = a.strip_prefix("--g2-select=") {
            g_selects[0] = v.to_string();
        } else if let Some(v) = a.strip_prefix("--g3-select=") {
            g_selects[1] = v.to_string();
        } else if let Some(v) = a.strip_prefix("--g4-select=") {
            g_selects[2] = v.to_string();
        } else if let Some(v) = a.strip_prefix("--open-dialog=") {
            open_dialog = v.to_string();
        } else if let Some(v) = a.strip_prefix("--close-desktop=") {
            close_desktop_idx = v.parse().ok();
        } else if !a.starts_with("--") {
            open_files.push(PathBuf::from(a));
        }
    }
    eframe::run_native(
        "CANLog Studio",
        options,
        Box::new(move |cc| {
            let mut app = app::App::new(cc);
            if !theme.is_empty() {
                app.debug_set_theme(&cc.egui_ctx, &theme);
            }
            if !desktop.is_empty() {
                app.debug_set_desktop(&desktop);
            }
            let mut log_files: Vec<PathBuf> = Vec::new();
            for path in &open_files {
                let ext = path
                    .extension()
                    .map(|e| e.to_string_lossy().to_ascii_lowercase())
                    .unwrap_or_default();
                if ext == "clp" || ext == "json" {
                    app.open_project_path(path.clone());
                } else {
                    log_files.push(path.clone());
                }
            }
            if !log_files.is_empty() {
                app.open_log_paths(log_files);
            }
            if add_traces > 1 {
                app.debug_add_trace_instances(add_traces);
            }
            if add_graphics > 1 {
                app.debug_add_graphics_instances(add_graphics);
            }
            for (i, f) in t_filters.iter().enumerate() {
                if !f.is_empty() {
                    app.debug_set_trace_filter_at(i + 1, f);
                }
            }
            for (i, s) in g_selects.iter().enumerate() {
                if !s.is_empty() {
                    app.debug_select_signal_at(i + 1, s);
                }
            }
            if let Some(i) = close_desktop_idx {
                app.debug_close_desktop(i);
            }
            if !open_dialog.is_empty() {
                app.debug_open_dialog(&open_dialog);
            }
            if !cols.is_empty() {
                app.debug_show_columns(&cols);
            }
            if !filter.is_empty() {
                app.debug_set_filter(&filter);
            }
            if !move_bus.is_empty() {
                app.debug_move_bus(&move_bus);
            }
            if !mode.is_empty() {
                app.debug_set_mode(&mode);
            }
            if !sort.is_empty() {
                app.debug_set_sort(&sort);
            }
            if !timefmt.is_empty() {
                app.debug_set_time_format(&timefmt);
            }
            if !jump.is_empty() {
                app.debug_jump(&jump);
            }
            if let Some(r) = row {
                app.debug_select_row(r);
            }
            if !expand.is_empty() {
                app.debug_expand(&expand);
            }
            if !select.is_empty() {
                app.debug_select_signal(&select);
            }
            if !gopt.is_empty() {
                app.debug_graph_opts(&gopt);
            }
            if !tab.is_empty() {
                app.debug_set_view(&tab);
            }
            if !wins.is_empty() {
                app.debug_set_windows(&wins);
            }
            if let Some(p) = shot {
                app.set_shot(p);
            }
            if !layout.is_empty() {
                app.debug_set_layout(&layout);
                if layout_frame > 0 {
                    app.debug_set_layout_delay(layout_frame);
                }
            }
            if debug_layout_menu {
                app.debug_show_layout_menu();
            }
            Ok(Box::new(app))
        }),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

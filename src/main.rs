//! kairn — TUI IDE entry point.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;

use clap::Parser;
use txv_core::program::Program;
use txv_core::run::Backend;
use txv_render::backend::CrosstermBackend;
use txv_widgets::tiled_workspace::TiledWorkspace;

use kairn::app_init::build_app;
use kairn::commands::{OpenFileRequest, RootsChangedData, CM_OPEN_FILE, CM_OPEN_FILE_FOCUS, CM_ROOTS_CHANGED};
use kairn::handler::{downcast_desktop, handle_command, AppState};
use kairn::init;
use kairn::mcp::bridge::run_mcp_bridge;
use kairn::mcp::commands::McpCommandQueue;
use kairn::mcp::listener::SharedCommandQueue;
use kairn::mcp::permissions::new_permission_table;
use kairn::mcp::socket_path::socket_path;
use kairn::session;
use kairn::startup;
use kairn::{report_event, session_persist};

#[derive(Parser)]
#[command(name = "kairn", about = "TUI IDE")]
struct Cli {
    /// File or directory to open
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Log file (default: .kairn.log)
    #[arg(short = 'l', long = "log", default_value = ".kairn.log")]
    log_file: PathBuf,

    /// Log level (error, warn, info, debug, trace)
    #[arg(short = 'L', long = "log-level", default_value = "info")]
    log_level: String,

    /// Run as MCP bridge (stdin↔socket proxy) and exit
    #[arg(long = "mcp-connect")]
    mcp_connect: bool,

    /// Tell the running kairn about an agent hook event (stdin: hook JSON) and exit
    #[arg(long = "report-event")]
    report_event: bool,

    /// Write default user config to ~/.config/kairn/init.tcl
    #[arg(long = "init-home")]
    init_home: bool,

    /// Write default project config to .kairn/init.tcl
    #[arg(long = "init-wp", alias = "init-workplace")]
    init_wp: bool,
}

fn main() -> anyhow::Result<()> {
    startup::install_panic_hook();
    let cli = Cli::parse();

    if let Some(result) = handle_early_exit(&cli) {
        return result;
    }

    let root_dir = fs::canonicalize(&cli.path)?;
    let (root_dir, open_file) = startup::resolve_root_and_file(root_dir);
    let sock_path = socket_path(&root_dir);
    startup::check_already_running(&sock_path);

    let mcp_permissions = new_permission_table();
    let (mcp_snapshot, mcp_cmd_queue, mcp_socket) =
        startup::start_mcp(&root_dir, &sock_path, Some(Arc::clone(&mcp_permissions)));
    startup::init_logging(&cli.log_file, &cli.log_level)?;

    let saved_session = session::load_session(&root_dir);
    let (mut program, mut app_state) = build_app(&root_dir);
    app_state.script_mut().set_permissions(mcp_permissions);
    app_state.set_mcp_snapshot(Arc::clone(&mcp_snapshot));
    let _ = startup::PANIC_MESSAGES.set(app_state.messages().clone());

    if let Some(ref sess) = saved_session {
        let desktop = program.desktop_mut();
        if let Some(d) = downcast_desktop(desktop) {
            startup::restore_saved_session(d, sess, &root_dir, &mut app_state);
        }
    }

    run_app(
        &root_dir,
        &mut app_state,
        &mut program,
        &open_file,
        &saved_session,
        mcp_cmd_queue,
    )?;
    shutdown(&mut app_state, &root_dir, &sock_path, &mcp_socket);
    Ok(())
}

fn handle_early_exit(cli: &Cli) -> Option<anyhow::Result<()>> {
    if cli.mcp_connect {
        return Some(run_mcp_bridge().map_err(|e| anyhow::anyhow!("MCP bridge failed: {e}")));
    }
    if cli.report_event {
        process::exit(report_event::run());
    }
    if cli.init_home {
        return Some(init::init_home_config());
    }
    if cli.init_wp {
        return Some(init::init_wp_config(&cli.path));
    }
    if env::var("KAIRN_SUSPENDED").is_ok() {
        eprintln!("kairn is already running (suspended). Use 'exit' to return.");
        process::exit(1);
    }
    None
}

fn run_app(
    root_dir: &std::path::Path,
    app_state: &mut AppState,
    program: &mut Program,
    open_file: &Option<PathBuf>,
    saved_session: &Option<session::schema::SessionState>,
    mcp_cmd_queue: SharedCommandQueue,
) -> anyhow::Result<()> {
    let mut backend = init_backend(app_state, &mcp_cmd_queue);

    push_initial_open(program, open_file, saved_session, root_dir);

    // Notify tree of restored roots
    if app_state.roots().paths().len() > 1 {
        let data = RootsChangedData::from_roots(app_state.roots());
        program.sink().push_broadcast(CM_ROOTS_CHANGED, Some(Box::new(data)));
    }

    program.run(&mut backend, |ctx| {
        handle_command(ctx, app_state);
    });

    app_state.lsp_shutdown_all();
    app_state.iterm_mut().clear();
    save_session_on_exit(program, app_state);
    Ok(())
}

fn save_session_on_exit(program: &mut Program, app_state: &AppState) {
    if let Some(desktop) = program
        .desktop_mut()
        .as_any_mut()
        .and_then(|a| a.downcast_mut::<TiledWorkspace>())
    {
        session_persist::save_now(desktop, app_state);
    }
}

fn init_backend(app_state: &mut AppState, mcp_cmd_queue: &SharedCommandQueue) -> CrosstermBackend {
    let color_mode = startup::detect_truecolor_mode();
    let backend = CrosstermBackend::new(color_mode);
    app_state.set_waker(backend.waker());
    app_state.lsp_set_waker(backend.waker());

    // Start file rename watcher
    let waker = backend.waker();
    use kairn::file_rename_watcher::FileRenameWatcher;
    let rw = FileRenameWatcher::new(app_state.root_dir(), waker);
    app_state.set_rename_watcher(rw);

    let cmd_queue = McpCommandQueue::new(backend.waker());
    app_state.set_mcp_commands(cmd_queue.clone());
    if let Ok(mut guard) = mcp_cmd_queue.lock() {
        *guard = Some(cmd_queue);
    }
    backend
}

fn shutdown(
    _app_state: &mut AppState,
    _root_dir: &std::path::Path,
    sock_path: &std::path::Path,
    mcp_socket: &Result<PathBuf, String>,
) {
    if mcp_socket.is_ok() {
        let _ = fs::remove_file(sock_path);
    }
}

fn push_initial_open(
    program: &Program,
    open_file: &Option<PathBuf>,
    saved_session: &Option<session::schema::SessionState>,
    root_dir: &std::path::Path,
) {
    if let Some(ref file_path) = open_file {
        program.sink().push_command(
            CM_OPEN_FILE_FOCUS,
            Some(Box::new(OpenFileRequest::new(file_path.clone()))),
        );
    } else if let Some(ref sess) = saved_session {
        for tab in sess.editor_tabs() {
            let path = root_dir.join(tab.path());
            program
                .sink()
                .push_command(CM_OPEN_FILE, Some(Box::new(OpenFileRequest::new(path))));
        }
    }
}

pub mod apps;
pub mod cli;
pub mod install;
pub mod lnk;
pub mod registry;
pub mod replace;
pub mod replace_map;
pub mod source;
pub mod vlc;
pub mod win;

use apps::AppDef;
pub use apps::Edition;
use install::PayloadFile;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use win::{BOOL, HBRUSH, HDC, HFONT, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM, WndClassEx};

/// Upper bound for the checkbox rows in UiState. Each edition currently has
/// ten applications; keeping the fixed-size array avoids allocating.
const MAX_ROWS: usize = 11;

const IDOK: usize = 1;
const IDCANCEL: usize = 2;
const ID_SELECT_ALL: usize = 201;
const ID_SELECT_NONE: usize = 202;
const ID_DESKTOP: usize = 203;
const ID_UNINSTALL: usize = 204;
const ID_SOURCE: usize = 205;
const ID_REPLACE: usize = 206;

const ID_HEADER: usize = 210;
const ID_SUBTITLE: usize = 211;
const ID_APPS_LABEL: usize = 212;
const ID_SEPARATOR: usize = 213;
const ID_STATUS: usize = 220;
const ID_ROW_BASE: usize = 1000;
const ID_ROW_STATUS_BASE: usize = 1100;

const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_SETFONT: u32 = 0x0030;
const BN_CLICKED: u32 = 0;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const SS_RIGHT: u32 = 0x0000_0002;
const SS_CENTERIMAGE: u32 = 0x0000_0200;
const SS_NOPREFIX: u32 = 0x0000_0080;
const SS_ETCHEDHORZ: u32 = 0x0000_0010;
const MB_OKCANCEL: u32 = 0x0000_0001;
const MB_ICONWARNING: u32 = 0x0000_0030;
const MB_DEFBUTTON2: u32 = 0x0000_0100;

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;

const COLOR_BG: u32 = rgb(246, 247, 249);
const COLOR_WHITE: u32 = rgb(255, 255, 255);
const COLOR_TEXT: u32 = rgb(28, 28, 30);
const COLOR_MUTED: u32 = rgb(92, 95, 102);
const COLOR_GREEN: u32 = rgb(0, 118, 65);

const fn rgb(red: u32, green: u32, blue: u32) -> u32 {
    red | (green << 8) | (blue << 16)
}

fn app_title(edition: Edition) -> String {
    format!("Windows Lite Apps Installer - {}", edition.label())
}

fn window_class(edition: Edition) -> &'static str {
    match edition {
        Edition::Win10 => "WindowsLiteAppsInstallerWindow10",
        Edition::Win11 => "WindowsLiteAppsInstallerWindow11",
    }
}

#[derive(Clone, Copy)]
struct Row {
    checkbox: HWND,
    status: HWND,
}

const EMPTY_ROW: Row = Row {
    checkbox: null_mut(),
    status: null_mut(),
};

struct UiState {
    edition: Edition,
    payload: &'static [PayloadFile],
    hinstance: HINSTANCE,
    hwnd: HWND,
    dpi: u32,
    font_title: HFONT,
    font_ui: HFONT,
    font_bold: HFONT,
    font_small: HFONT,
    bg_brush: HBRUSH,
    white_brush: HBRUSH,
    subtitle: HWND,
    apps: Vec<&'static AppDef>,
    rows: [Row; MAX_ROWS],
    installed: [bool; MAX_ROWS],
    select_all: HWND,
    select_none: HWND,
    desktop: HWND,
    source: HWND,
    replace: HWND,
    status: HWND,
    install_button: HWND,
    uninstall_button: HWND,
    close_button: HWND,
}

/// Single UI state pointer. It is only touched on the UI thread, and the
/// window is created after the pointer is assigned.
static mut STATE_PTR: *mut UiState = null_mut();

impl UiState {
    fn set_busy(&self, busy: bool) {
        let enable: BOOL = if busy { 0 } else { 1 };
        unsafe {
            win::EnableWindow(self.install_button, enable);
            win::EnableWindow(self.uninstall_button, enable);
            win::EnableWindow(self.select_all, enable);
            win::EnableWindow(self.select_none, enable);
            win::EnableWindow(self.desktop, enable);
            win::EnableWindow(self.source, enable);
            win::EnableWindow(self.replace, enable);
            win::EnableWindow(self.close_button, enable);
        }
    }
}

fn make_font(pixel_height: i32, weight: i32, dpi: u32) -> HFONT {
    let height = -(((pixel_height as f64) * (dpi as f64) / 96.0).round() as i32).max(1);
    let face = win::wide("Segoe UI");
    unsafe {
        win::CreateFontW(
            height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr(),
        )
    }
}

fn is_checked(hwnd: HWND) -> bool {
    if hwnd.is_null() {
        return false;
    }
    unsafe { win::SendMessageW(hwnd, win::BM_GETCHECK, 0, 0) == win::BST_CHECKED as LRESULT }
}

fn set_checked(hwnd: HWND, checked: bool) {
    if hwnd.is_null() {
        return;
    }
    let value = if checked {
        win::BST_CHECKED
    } else {
        win::BST_UNCHECKED
    };
    unsafe {
        win::SendMessageW(hwnd, win::BM_SETCHECK, value, 0);
    }
}

fn set_text(hwnd: HWND, text: &str) {
    if hwnd.is_null() {
        return;
    }
    let wide = win::wide(text);
    unsafe {
        win::SetWindowTextW(hwnd, wide.as_ptr());
    }
}

fn message_box_owner(hwnd: HWND, text: &str, caption: &str, flags: u32) -> i32 {
    let w_text = win::wide(text);
    let w_caption = win::wide(caption);
    unsafe { win::MessageBoxW(hwnd, w_text.as_ptr(), w_caption.as_ptr(), flags) }
}

fn plural(count: usize) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

unsafe fn add_control(
    hinstance: HINSTANCE,
    parent: HWND,
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: usize,
    font: HFONT,
) -> HWND {
    let w_class = win::wide(class);
    let w_text = win::wide(text);
    let hwnd = win::CreateWindowExW(
        ex_style,
        w_class.as_ptr(),
        w_text.as_ptr(),
        style,
        x,
        y,
        width,
        height,
        parent,
        id as win::HMENU,
        hinstance,
        null_mut(),
    );
    if !hwnd.is_null() && !font.is_null() {
        win::SendMessageW(hwnd, WM_SETFONT, font as WPARAM, 1);
    }
    hwnd
}

fn create_controls(st: &mut UiState, hwnd: HWND) {
    let dpi_scale = st.dpi as f64 / 96.0;
    let px = |value: i32| -> i32 { ((value as f64) * dpi_scale).round() as i32 };

    let margin = px(20);
    let content_width = px(760) - margin * 2;
    let child = win::WS_CHILD | win::WS_VISIBLE;
    let label_style = child | win::SS_LEFT | SS_NOPREFIX;

    let edition = st.edition;
    let listed = apps::for_edition(edition);
    let row_count = listed.len().min(MAX_ROWS);
    st.apps = listed;

    unsafe {
        // Heading and introduction.
        add_control(
            st.hinstance,
            hwnd,
            "STATIC",
            "Windows Lite Apps Installer",
            label_style,
            0,
            margin,
            px(14),
            content_width,
            px(34),
            ID_HEADER,
            st.font_title,
        );
        let intro = format!(
            "Install or remove the applications included in this {} installer for the current user. No administrator rights are required.",
            edition.label()
        );
        st.subtitle = add_control(
            st.hinstance,
            hwnd,
            "STATIC",
            &intro,
            label_style,
            0,
            margin,
            px(48),
            content_width,
            px(20),
            ID_SUBTITLE,
            st.font_small,
        );
        add_control(
            st.hinstance,
            hwnd,
            "STATIC",
            "",
            child | SS_ETCHEDHORZ,
            0,
            margin,
            px(76),
            content_width,
            px(2),
            ID_SEPARATOR,
            null_mut(),
        );
        add_control(
            st.hinstance,
            hwnd,
            "STATIC",
            &format!("Applications in this installer ({row_count})"),
            label_style,
            0,
            margin,
            px(84),
            content_width,
            px(20),
            ID_APPS_LABEL,
            st.font_bold,
        );

        // One checkbox and one status label per application.
        let rows_y = px(108);
        let row_height = px(34);
        let status_width = px(130);
        let checkbox_width = content_width - status_width - px(8);
        let mut rows = [EMPTY_ROW; MAX_ROWS];
        for (index, app) in st.apps.iter().enumerate().take(row_count) {
            let y = rows_y + index as i32 * row_height;
            let label = format!("{} {}  -  {}", app.name, app.version, app.description);
            rows[index].checkbox = add_control(
                st.hinstance,
                hwnd,
                "BUTTON",
                &label,
                child | win::WS_TABSTOP | BS_AUTOCHECKBOX,
                0,
                margin,
                y,
                checkbox_width,
                row_height,
                ID_ROW_BASE + index,
                st.font_ui,
            );
            rows[index].status = add_control(
                st.hinstance,
                hwnd,
                "STATIC",
                "Not installed",
                child | SS_RIGHT | SS_CENTERIMAGE | SS_NOPREFIX,
                0,
                margin + content_width - status_width,
                y,
                status_width,
                row_height,
                ID_ROW_STATUS_BASE + index,
                st.font_small,
            );
        }
        st.rows = rows;

        // Selection helpers and the optional shortcut and source flags.
        let select_y = rows_y + row_count as i32 * row_height + px(10);
        let select_height = px(30);
        let button_style = child | win::WS_TABSTOP | win::BS_PUSHBUTTON;
        st.select_all = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Select all",
            button_style,
            0,
            margin,
            select_y,
            px(96),
            select_height,
            ID_SELECT_ALL,
            st.font_ui,
        );
        st.select_none = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Select none",
            button_style,
            0,
            margin + px(104),
            select_y,
            px(96),
            select_height,
            ID_SELECT_NONE,
            st.font_ui,
        );
        st.desktop = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Create Desktop shortcuts",
            child | win::WS_TABSTOP | BS_AUTOCHECKBOX,
            0,
            margin + content_width - px(260),
            select_y,
            px(260),
            select_height,
            ID_DESKTOP,
            st.font_ui,
        );

        let source_y = select_y + select_height + px(8);
        st.source = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Download the latest source code from GitHub into Documents\\windows-lite-apps",
            child | win::WS_TABSTOP | BS_AUTOCHECKBOX,
            0,
            margin,
            source_y,
            content_width,
            px(24),
            ID_SOURCE,
            st.font_ui,
        );
        set_checked(st.source, true);

        let replace_y = source_y + px(28);
        st.replace = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Replace built-in Windows apps with the installed Lite apps (old shortcuts open the new apps)",
            child | win::WS_TABSTOP | BS_AUTOCHECKBOX,
            0,
            margin,
            replace_y,
            content_width,
            px(24),
            ID_REPLACE,
            st.font_ui,
        );
        set_checked(st.replace, replace::preference_enabled());

        // Read-only multiline status area.
        let status_y = replace_y + px(32);
        let status_height = px(52);
        st.status = add_control(
            st.hinstance,
            hwnd,
            "EDIT",
            "",
            child | win::ES_MULTILINE | win::ES_READONLY | win::ES_AUTOVSCROLL,
            win::WS_EX_CLIENTEDGE,
            margin,
            status_y,
            content_width,
            status_height,
            ID_STATUS,
            st.font_small,
        );
        set_text(
            st.status,
            "Select the applications to install. Start menu shortcuts are always created; Desktop shortcuts are optional. Installed apps can be removed later in Settings > Apps.",
        );

        // Primary actions.
        let buttons_y = status_y + status_height + px(10);
        let buttons_height = px(34);
        st.install_button = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Install selected",
            child | win::WS_TABSTOP | win::WS_GROUP | win::BS_DEFPUSHBUTTON,
            0,
            margin,
            buttons_y,
            px(160),
            buttons_height,
            IDOK,
            st.font_bold,
        );
        st.uninstall_button = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Uninstall selected",
            button_style,
            0,
            margin + px(170),
            buttons_y,
            px(170),
            buttons_height,
            ID_UNINSTALL,
            st.font_ui,
        );
        st.close_button = add_control(
            st.hinstance,
            hwnd,
            "BUTTON",
            "Close",
            button_style,
            0,
            margin + content_width - px(100),
            buttons_y,
            px(100),
            buttons_height,
            IDCANCEL,
            st.font_ui,
        );
    }

    refresh_installed(st);
}

/// Height of the installer window for a given number of application rows.
fn window_height_px(pixel: impl Fn(i32) -> i32, row_count: usize) -> i32 {
    let rows_y = pixel(108);
    let select_y = rows_y + row_count as i32 * pixel(34) + pixel(10);
    let source_y = select_y + pixel(30) + pixel(8);
    let replace_y = source_y + pixel(28);
    let status_y = replace_y + pixel(32);
    let buttons_y = status_y + pixel(52) + pixel(10);
    buttons_y + pixel(34) + pixel(18)
}

/// Chooses the effective DPI used for layout and fonts. Normally this is the
/// system DPI, but on small or heavily scaled displays it is reduced so the
/// whole installer window, including its buttons, still fits in the work area.
fn fit_dpi(base_dpi: u32, row_count: usize, work_width: i32, work_height: i32) -> u32 {
    let base_dpi = base_dpi.max(96) as f64;
    let base_height = window_height_px(|value| value, row_count) as f64;
    let desired_width = 760.0 * base_dpi / 96.0;
    let desired_height = base_height * base_dpi / 96.0;
    // Leave room for the window borders, title bar and taskbar.
    let available_width = (work_width as f64 - 32.0).max(320.0);
    let available_height = (work_height as f64 - 56.0).max(300.0);
    let mut fit = 1.0_f64;
    if desired_width > available_width {
        fit = fit.min(available_width / desired_width);
    }
    if desired_height > available_height {
        fit = fit.min(available_height / desired_height);
    }
    (base_dpi * fit).round().max(72.0) as u32
}

fn refresh_installed(st: &mut UiState) {
    let locations = install::Locations::discover();
    let count = st.apps.len().min(MAX_ROWS);
    for index in 0..count {
        let app = st.apps[index];
        let installed = install::is_installed(&locations, app);
        st.installed[index] = installed;
        set_text(
            st.rows[index].status,
            if installed {
                "Installed"
            } else {
                "Not installed"
            },
        );
        unsafe {
            win::InvalidateRect(st.rows[index].status, null(), 1);
        }
    }
}

fn selected_apps(st: &UiState) -> Vec<&'static AppDef> {
    let mut selected = Vec::new();
    for (index, app) in st.apps.iter().enumerate().take(MAX_ROWS) {
        if is_checked(st.rows[index].checkbox) {
            selected.push(*app);
        }
    }
    selected
}

fn select_all(st: &UiState, checked: bool) {
    for row in st.rows.iter() {
        set_checked(row.checkbox, checked);
    }
}

fn show_errors(hwnd: HWND, title: &str, heading: &str, errors: &[String]) {
    let text = format!("{heading}\n\n{}", errors.join("\n\n"));
    message_box_owner(hwnd, &text, title, win::MB_OK | win::MB_ICONERROR);
}

fn show_warnings(hwnd: HWND, title: &str, heading: &str, warnings: &[String]) {
    let text = format!("{heading}\n\n{}", warnings.join("\n\n"));
    message_box_owner(
        hwnd,
        &text,
        title,
        win::MB_OK | MB_ICONWARNING,
    );
}

fn perform_install(st: &mut UiState) {
    let title = app_title(st.edition);
    let selected = selected_apps(st);
    if selected.is_empty() {
        message_box_owner(
            st.hwnd,
            "Select at least one application to install.",
            &title,
            win::MB_OK | win::MB_ICONINFORMATION,
        );
        return;
    }
    let current_exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            show_errors(
                st.hwnd,
                &title,
                "Could not start the installation.",
                &[format!("The installer path could not be determined: {error}")],
            );
            return;
        }
    };

    let desktop = is_checked(st.desktop);
    let download_source = is_checked(st.source);
    let replace_defaults = is_checked(st.replace);
    let edition = st.edition;
    let locations = install::Locations::discover();
    let total = selected.len();

    st.set_busy(true);
    set_text(
        st.status,
        &format!(
            "Installing {total} application{} for the current user...",
            plural(total)
        ),
    );
    unsafe {
        win::UpdateWindow(st.hwnd);
    }

    let mut replace_error = replace::set_preference(replace_defaults).err();

    let mut succeeded = 0usize;
    let mut errors = Vec::new();
    for app in &selected {
        match install::install_app(&locations, app, st.payload, edition, desktop, &current_exe) {
            Ok(()) => succeeded += 1,
            Err(error) => errors.push(format!("{}: {error}", app.name)),
        }
    }

    let mut source_note = String::new();
    let mut source_error = None;
    if download_source && errors.is_empty() {
        set_text(st.status, "Downloading the latest source code from GitHub...");
        unsafe {
            win::UpdateWindow(st.hwnd);
        }
        match source::download_source(&locations.source_root()) {
            Ok(summary) => {
                source_note = format!(
                    " Downloaded {} source file{} ({:.1} MiB) into {}.",
                    summary.files,
                    plural(summary.files),
                    summary.bytes as f64 / (1024.0 * 1024.0),
                    locations.source_root().display()
                );
            }
            Err(error) => source_error = Some(error),
        }
    } else if download_source {
        source_note = " The source code download was skipped because some applications failed.".into();
    }

    let mut replace_state = None;
    if replace_error.is_none() {
        match replace::sync(&locations, edition) {
            Ok(state) => replace_state = Some(state),
            Err(error) => replace_error = Some(error),
        }
    }

    st.set_busy(false);
    refresh_installed(st);

    let mut summary = if errors.is_empty() {
        let desktop_note = if desktop && succeeded > 0 {
            " Desktop shortcuts were also created."
        } else {
            ""
        };
        format!(
            "Installed or updated {succeeded} of {total} application{}. Start menu shortcuts are in the folder '{}'.{desktop_note}",
            plural(total),
            install::START_MENU_FOLDER
        )
    } else {
        format!(
            "Installed or updated {succeeded} of {total} application{}; {} failed. See the message for details.",
            plural(total),
            errors.len()
        )
    };
    summary.push_str(&source_note);
    if source_error.is_some() {
        summary.push_str(" The source code download failed; see the warning for details.");
    }
    match replace_state {
        Some(replace::ReplaceState::Active) => {
            summary.push_str(" Built-in Windows apps now open the installed Lite apps.");
        }
        Some(replace::ReplaceState::Pending) if replace_defaults => {
            summary.push_str(" Replacement takes effect once a supported Lite app is installed.");
        }
        _ => {}
    }
    if replace_error.is_some() {
        summary.push_str(" The built-in app replacement failed; see the warning for details.");
    }
    set_text(st.status, &summary);

    if !errors.is_empty() {
        show_errors(
            st.hwnd,
            &title,
            "Some applications could not be installed or updated.",
            &errors,
        );
    }
    if let Some(error) = source_error {
        show_warnings(
            st.hwnd,
            &title,
            "The applications were processed, but the latest source code could not be downloaded from GitHub.",
            &[error],
        );
    }
    if let Some(error) = replace_error {
        show_warnings(
            st.hwnd,
            &title,
            "The installed apps are ready, but the built-in Windows apps could not be redirected.",
            &[error],
        );
    }
}

/// Applies a click on the replacement checkbox immediately so the user does
/// not have to reinstall apps just to turn the redirection on or off.
fn apply_replace_toggle(st: &mut UiState) {
    let title = app_title(st.edition);
    let desired = is_checked(st.replace);
    let previous = replace::preference_enabled();
    let locations = install::Locations::discover();
    let result = replace::set_preference(desired).and_then(|()| replace::sync(&locations, st.edition));
    match result {
        Ok(replace::ReplaceState::Active) => set_text(
            st.status,
            "Built-in Windows apps now open the installed Lite apps, including from old shortcuts. Uncheck this option to restore the original apps.",
        ),
        Ok(replace::ReplaceState::Pending) => set_text(
            st.status,
            "Replacement is on. It will take effect when a supported Lite app is installed.",
        ),
        Ok(replace::ReplaceState::Disabled) => {
            set_text(st.status, "The original Windows apps open normally again.");
        }
        Err(error) => {
            let _ = replace::set_preference(previous);
            let _ = replace::sync(&locations, st.edition);
            set_checked(st.replace, previous);
            set_text(st.status, "The built-in app replacement could not be changed.");
            show_warnings(
                st.hwnd,
                &title,
                "The built-in Windows apps could not be redirected.",
                &[error],
            );
        }
    }
}

fn perform_uninstall(st: &mut UiState) {
    let title = app_title(st.edition);
    let selected = selected_apps(st);
    if selected.is_empty() {
        message_box_owner(
            st.hwnd,
            "Select at least one application to uninstall.",
            &title,
            win::MB_OK | win::MB_ICONINFORMATION,
        );
        return;
    }

    let total = selected.len();
    let prompt = format!(
        "Uninstall {total} selected application{}?\n\nThis removes their program files, Start menu and Desktop shortcuts, and their entries in Settings > Apps. Your saved settings and documents are kept.",
        plural(total)
    );
    let answer = message_box_owner(
        st.hwnd,
        &prompt,
        &title,
        MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2,
    );
    if answer != IDOK as i32 {
        return;
    }

    let current_exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            show_errors(
                st.hwnd,
                &title,
                "Could not start the uninstallation.",
                &[format!("The installer path could not be determined: {error}")],
            );
            return;
        }
    };

    let edition = st.edition;
    let locations = install::Locations::discover();
    st.set_busy(true);
    set_text(
        st.status,
        &format!("Uninstalling {total} application{}...", plural(total)),
    );
    unsafe {
        win::UpdateWindow(st.hwnd);
    }

    let mut succeeded = 0usize;
    let mut errors = Vec::new();
    for app in &selected {
        match install::uninstall_app(&locations, app, st.payload) {
            Ok(()) => succeeded += 1,
            Err(error) => errors.push(format!("{}: {error}", app.name)),
        }
    }
    install::cleanup_if_empty(&locations, edition, &current_exe);
    // If some apps from this or the other edition remain, refresh the
    // replacement state; when no replaceable app is left the original
    // Windows apps are restored automatically.
    let replace_error = replace::sync(&locations, edition).err();

    st.set_busy(false);
    refresh_installed(st);

    let mut summary = if errors.is_empty() {
        format!(
            "Uninstalled {succeeded} of {total} application{}. Saved app settings and documents were left in place.",
            plural(total)
        )
    } else {
        format!(
            "Uninstalled {succeeded} of {total} application{}; {} failed. Close running apps and try again. See the message for details.",
            plural(total),
            errors.len()
        )
    };
    if replace_error.is_some() {
        summary.push_str(" The built-in app replacement could not be updated; see the warning.");
    }
    set_text(st.status, &summary);

    if !errors.is_empty() {
        show_errors(
            st.hwnd,
            &title,
            "Some applications could not be uninstalled.",
            &errors,
        );
    }
    if let Some(error) = replace_error {
        show_warnings(
            st.hwnd,
            &title,
            "The applications were removed, but the built-in app replacement could not be updated.",
            &[error],
        );
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == win::WM_CREATE {
        if !STATE_PTR.is_null() {
            let st = &mut *STATE_PTR;
            st.hwnd = hwnd;
            create_controls(st, hwnd);
        }
        return 0;
    }

    if STATE_PTR.is_null() {
        return win::DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *STATE_PTR;

    match msg {
        win::WM_COMMAND => {
            let control_id = (wparam & 0xFFFF) as usize;
            let notification = ((wparam >> 16) & 0xFFFF) as u32;
            if control_id == IDOK {
                if notification == BN_CLICKED {
                    perform_install(st);
                }
                return 0;
            }
            if control_id == ID_UNINSTALL {
                if notification == BN_CLICKED {
                    perform_uninstall(st);
                }
                return 0;
            }
            if control_id == ID_REPLACE && notification == BN_CLICKED {
                apply_replace_toggle(st);
                return 0;
            }
            if control_id == IDCANCEL {
                if notification == BN_CLICKED {
                    win::DestroyWindow(hwnd);
                }
                return 0;
            }
            if control_id == ID_SELECT_ALL && notification == BN_CLICKED {
                select_all(st, true);
                return 0;
            }
            if control_id == ID_SELECT_NONE && notification == BN_CLICKED {
                select_all(st, false);
                return 0;
            }
            0
        }
        WM_CTLCOLORSTATIC => {
            let hdc = wparam as HDC;
            let control = lparam as HWND;

            if control == st.status {
                // Read-only edit control: keep a white document background.
                win::SetBkColor(hdc, COLOR_WHITE);
                win::SetTextColor(hdc, rgb(36, 37, 42));
                return st.white_brush as LRESULT;
            }

            win::SetBkColor(hdc, COLOR_BG);
            let mut text_color = COLOR_TEXT;
            if control == st.subtitle {
                text_color = COLOR_MUTED;
            } else {
                for index in 0..MAX_ROWS {
                    if control == st.rows[index].status {
                        text_color = if st.installed[index] {
                            COLOR_GREEN
                        } else {
                            COLOR_MUTED
                        };
                        break;
                    }
                }
            }
            win::SetTextColor(hdc, text_color);
            st.bg_brush as LRESULT
        }
        win::WM_CLOSE => {
            win::DestroyWindow(hwnd);
            0
        }
        win::WM_DESTROY => {
            win::PostQuitMessage(0);
            0
        }
        _ => win::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_gui(edition: Edition, payload: &'static [PayloadFile]) {
    unsafe {
        // Per-monitor DPI awareness v2. Falls back silently where unsupported.
        win::SetProcessDpiAwarenessContext((-4isize) as *mut c_void);
    }

    let com_initialized = win::co_init();
    let hinstance = unsafe { win::GetModuleHandleW(null()) };
    let base_dpi = unsafe { win::GetDpiForSystem() }.max(96);
    let row_count = apps::for_edition(edition).len().min(MAX_ROWS);
    let (work_width, work_height) = match win::work_area() {
        Some(rect) => (rect.width(), rect.height()),
        None => unsafe {
            (
                win::GetSystemMetrics(SM_CXSCREEN),
                win::GetSystemMetrics(SM_CYSCREEN) - 48,
            )
        },
    };
    let dpi = fit_dpi(base_dpi, row_count, work_width, work_height);
    let background_brush = unsafe { win::CreateSolidBrush(COLOR_BG) };
    let white_brush = unsafe { win::CreateSolidBrush(COLOR_WHITE) };
    let title = app_title(edition);

    let mut state = Box::new(UiState {
        edition,
        payload,
        hinstance,
        hwnd: null_mut(),
        dpi,
        font_title: make_font(24, 600, dpi),
        font_ui: make_font(14, 400, dpi),
        font_bold: make_font(14, 600, dpi),
        font_small: make_font(13, 400, dpi),
        bg_brush: background_brush,
        white_brush,
        subtitle: null_mut(),
        apps: apps::for_edition(edition),
        rows: [EMPTY_ROW; MAX_ROWS],
        installed: [false; MAX_ROWS],
        select_all: null_mut(),
        select_none: null_mut(),
        desktop: null_mut(),
        source: null_mut(),
        replace: null_mut(),
        status: null_mut(),
        install_button: null_mut(),
        uninstall_button: null_mut(),
        close_button: null_mut(),
    });

    let class_name = win::wide(window_class(edition));
    let window_title = win::wide(&title);
    let wnd_class = WndClassEx {
        cb_size: std::mem::size_of::<WndClassEx>() as u32,
        style: 0,
        wnd_proc: Some(window_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinstance,
        h_icon: unsafe { win::LoadIconW(null_mut(), win::IDI_APPLICATION as *const u16) },
        h_cursor: unsafe { win::LoadCursorW(null_mut(), win::IDC_ARROW as *const u16) },
        hbr_background: background_brush,
        menu_name: null(),
        class_name: class_name.as_ptr(),
        h_icon_sm: unsafe { win::LoadIconW(null_mut(), win::IDI_APPLICATION as *const u16) },
    };

    if unsafe { win::RegisterClassExW(&wnd_class) } == 0 {
        let _ = message_box_owner(
            null_mut(),
            "The installer window class could not be registered.",
            &title,
            win::MB_OK | win::MB_ICONERROR,
        );
        cleanup_gui(&state, com_initialized);
        return;
    }

    let style = win::WS_OVERLAPPED | win::WS_CAPTION | win::WS_SYSMENU | win::WS_MINIMIZEBOX;
    let dpi_scale = dpi as f64 / 96.0;
    let px = |value: i32| -> i32 { ((value as f64) * dpi_scale).round() as i32 };
    let mut window_rect = win::Rect {
        left: 0,
        top: 0,
        right: px(760),
        bottom: window_height_px(px, row_count),
    };
    unsafe {
        win::AdjustWindowRectEx(&mut window_rect, style, 0, 0);
    }
    let window_width = window_rect.width().max(1);
    let window_height = window_rect.height().max(1);
    let screen_width = unsafe { win::GetSystemMetrics(SM_CXSCREEN) };
    let screen_height = unsafe { win::GetSystemMetrics(SM_CYSCREEN) };
    let x = ((screen_width - window_width) / 2).max(0);
    let y = ((screen_height - window_height) / 2).max(0);

    let state_ptr = &mut *state as *mut UiState;
    unsafe {
        STATE_PTR = state_ptr;
    }

    let hwnd = unsafe {
        win::CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_title.as_ptr(),
            style,
            x,
            y,
            window_width,
            window_height,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut(),
        )
    };

    if hwnd.is_null() {
        let _ = message_box_owner(
            null_mut(),
            "The installer window could not be created.",
            &title,
            win::MB_OK | win::MB_ICONERROR,
        );
        unsafe {
            STATE_PTR = null_mut();
        }
        cleanup_gui(&state, com_initialized);
        return;
    }

    unsafe {
        win::ShowWindow(hwnd, win::SW_SHOW);
        win::UpdateWindow(hwnd);
        if !state.rows[0].checkbox.is_null() {
            win::SetFocus(state.rows[0].checkbox);
        }
    }

    let mut msg: win::Msg = unsafe { std::mem::zeroed() };
    loop {
        let result = unsafe { win::GetMessageW(&mut msg, null_mut(), 0, 0) };
        if result <= 0 {
            break;
        }
        unsafe {
            if win::IsDialogMessageW(hwnd, &mut msg) != 0 {
                continue;
            }
            win::TranslateMessage(&msg);
            win::DispatchMessageW(&msg);
        }
    }

    // The user may have uninstalled everything from the GUI and then kept the
    // window open. The cleanup scheduled during that uninstall could not
    // delete the still-running helper, so run it again as the window closes.
    if let Ok(current_exe) = std::env::current_exe() {
        let locations = install::Locations::discover();
        install::cleanup_on_gui_close(&locations, edition, &current_exe);
    }

    unsafe {
        STATE_PTR = null_mut();
    }
    cleanup_gui(&state, com_initialized);
}

fn cleanup_gui(state: &UiState, com_initialized: bool) {
    unsafe {
        for object in [
            state.font_title,
            state.font_ui,
            state.font_bold,
            state.font_small,
            state.bg_brush,
            state.white_brush,
        ] {
            if !object.is_null() {
                win::DeleteObject(object);
            }
        }
    }
    if com_initialized {
        win::co_uninit();
    }
}

// ---------------------------------------------------------------------------
// Command-line interface
// ---------------------------------------------------------------------------

fn resolve_ids(ids: &[String], edition: Edition) -> Result<Vec<&'static AppDef>, Vec<String>> {
    let mut apps = Vec::new();
    let mut errors = Vec::new();
    for id in ids {
        match apps::find_in_edition(id, edition) {
            Some(app) => apps.push(app),
            None => match apps::find(id) {
                Some(app) => errors.push(format!(
                    "{} ('{id}') is not included in the {} installer; use the {} installer.",
                    app.name,
                    edition.label(),
                    edition.other().label()
                )),
                None => errors.push(format!("Unknown application ID: '{id}'.")),
            },
        }
    }
    if errors.is_empty() {
        Ok(apps)
    } else {
        errors.push(format!(
            "Valid IDs for this installer: {}.",
            apps::for_edition(edition)
                .iter()
                .map(|app| app.id)
                .collect::<Vec<_>>()
                .join(", ")
        ));
        Err(errors)
    }
}

fn cli_fail(title: &str, errors: &[String], quiet: bool, code: i32) -> i32 {
    if quiet {
        message_box_owner(
            null_mut(),
            &errors.join("\n\n"),
            title,
            win::MB_OK | win::MB_ICONERROR,
        );
    } else {
        for error in errors {
            eprintln!("Error: {error}");
        }
    }
    code
}

fn cli_list(edition: Edition) -> i32 {
    let locations = install::Locations::discover();
    println!("Windows Lite Apps - {}", edition.label());
    println!("{:<24} {:<10} {:<14} {}", "ID", "VERSION", "STATUS", "NAME");
    for app in apps::for_edition(edition) {
        let status = if install::is_installed(&locations, app) {
            "installed"
        } else {
            "not installed"
        };
        println!(
            "{:<24} {:<10} {:<14} {}",
            app.id, app.version, status, app.name
        );
    }
    0
}

fn cli_install(
    title: &str,
    edition: Edition,
    payload: &'static [PayloadFile],
    selected: Vec<&'static AppDef>,
    desktop: bool,
    download_source: bool,
    replace_choice: Option<bool>,
    quiet: bool,
) -> i32 {
    let current_exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            return cli_fail(
                title,
                &[format!("The installer path could not be determined: {error}")],
                quiet,
                1,
            );
        }
    };
    let locations = install::Locations::discover();
    let total = selected.len();
    if !quiet {
        println!(
            "Installing {total} application{} for the current user...",
            plural(total)
        );
    }

    let mut replace_error = None;
    if let Some(enable) = replace_choice {
        if let Err(error) = replace::set_preference(enable) {
            replace_error = Some(error);
        }
    }

    let mut succeeded = 0usize;
    let mut errors = Vec::new();
    for app in &selected {
        match install::install_app(&locations, app, payload, edition, desktop, &current_exe) {
            Ok(()) => {
                succeeded += 1;
                if !quiet {
                    println!("  [installed] {} {}", app.name, app.version);
                }
            }
            Err(error) => {
                let message = format!("{}: {error}", app.name);
                if !quiet {
                    eprintln!("  [failed]    {message}");
                }
                errors.push(message);
            }
        }
    }

    if !errors.is_empty() {
        // Still fetch the source below only when all apps were handled; a
        // failed install is reported first and the source download is skipped.
        if replace_error.is_none() {
            if let Err(error) = replace::sync(&locations, edition) {
                replace_error = Some(error);
            }
        }
        if let Some(error) = replace_error {
            errors.push(format!("Built-in app replacement: {error}"));
        }
        return cli_fail(title, &errors, quiet, 1);
    }

    let mut source_note = String::new();
    if download_source {
        if !quiet {
            println!("Downloading the latest source code from GitHub...");
        }
        match source::download_source(&locations.source_root()) {
            Ok(summary) => {
                if !quiet {
                    println!(
                        "  [source]    {} file{} ({:.1} MiB) updated in {}",
                        summary.files,
                        plural(summary.files),
                        summary.bytes as f64 / (1024.0 * 1024.0),
                        locations.source_root().display()
                    );
                }
                source_note = format!(
                    " Latest source code: {} file{} updated in {}.",
                    summary.files,
                    plural(summary.files),
                    locations.source_root().display()
                );
            }
            Err(error) => {
                if quiet {
                    let text = format!(
                        "The applications were installed, but the latest source code could not be downloaded from GitHub:\n\n{error}"
                    );
                    message_box_owner(null_mut(), &text, title, win::MB_OK | MB_ICONWARNING);
                } else {
                    eprintln!("Warning: The source code download failed: {error}");
                }
                source_note = " The source code download failed; the applications were still installed.".into();
            }
        }
    }

    let mut replace_note = String::new();
    if replace_error.is_none() {
        match replace::sync(&locations, edition) {
            Ok(replace::ReplaceState::Active) => {
                if !quiet {
                    println!("  [replace]   Built-in Windows apps now open the installed Lite apps");
                }
                replace_note =
                    " Built-in Windows apps now open the installed Lite apps.".into();
            }
            Ok(replace::ReplaceState::Pending) => {
                if replace_choice == Some(true) {
                    if !quiet {
                        println!("  [replace]   Replacement is on and starts when a supported Lite app is installed");
                    }
                    replace_note = " Built-in app replacement is on and starts when a supported Lite app is installed.".into();
                }
            }
            Ok(replace::ReplaceState::Disabled) => {
                if replace_choice == Some(false) && !quiet {
                    println!("  [replace]   Original Windows apps restored");
                }
            }
            Err(error) => replace_error = Some(error),
        }
    }
    if let Some(error) = replace_error {
        if quiet {
            let text = format!(
                "The applications were installed, but the built-in Windows apps could not be redirected:\n\n{error}"
            );
            message_box_owner(null_mut(), &text, title, win::MB_OK | MB_ICONWARNING);
        } else {
            eprintln!("Warning: The built-in app replacement could not be updated: {error}");
        }
        replace_note = " Built-in app replacement could not be updated; the applications were still installed.".into();
    }

    if !quiet {
        let desktop_note = if desktop && succeeded > 0 {
            " Desktop shortcuts were also created."
        } else {
            ""
        };
        println!(
            "Done. Installed or updated {succeeded} of {total} application{}. Start menu shortcuts are in '{}'.{desktop_note}{source_note}{replace_note}",
            plural(total),
            install::START_MENU_FOLDER
        );
    }
    0
}

fn cli_uninstall(
    title: &str,
    edition: Edition,
    payload: &'static [PayloadFile],
    selected: Vec<&'static AppDef>,
    quiet: bool,
) -> i32 {
    let current_exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            return cli_fail(
                title,
                &[format!("The installer path could not be determined: {error}")],
                quiet,
                1,
            );
        }
    };
    let locations = install::Locations::discover();
    let total = selected.len();
    if !quiet {
        println!("Uninstalling {total} application{}...", plural(total));
    }

    let mut succeeded = 0usize;
    let mut errors = Vec::new();
    for app in &selected {
        match install::uninstall_app(&locations, app, payload) {
            Ok(()) => {
                succeeded += 1;
                if !quiet {
                    println!("  [removed]   {} {}", app.name, app.version);
                }
            }
            Err(error) => {
                let message = format!("{}: {error}", app.name);
                if !quiet {
                    eprintln!("  [failed]    {message}");
                }
                errors.push(message);
            }
        }
    }
    install::cleanup_if_empty(&locations, edition, &current_exe);
    let replace_error = replace::sync(&locations, edition).err();

    if !errors.is_empty() {
        if let Some(error) = replace_error {
            errors.push(format!("Built-in app replacement: {error}"));
        }
        return cli_fail(title, &errors, quiet, 1);
    }
    if let Some(error) = replace_error {
        cli_warn(
            title,
            &format!(
                "The applications were removed, but the built-in app replacement could not be updated: {error}"
            ),
            quiet,
        );
    }
    if !quiet {
        println!(
            "Done. Uninstalled {succeeded} of {total} application{}. Saved app settings and documents were left in place.",
            plural(total)
        );
    }
    0
}

fn cli_warn(title: &str, text: &str, quiet: bool) {
    if quiet {
        message_box_owner(null_mut(), text, title, win::MB_OK | MB_ICONWARNING);
    } else {
        eprintln!("Warning: {text}");
    }
}

fn cli_replace(title: &str, edition: Edition, enable: bool, quiet: bool) -> i32 {
    let locations = install::Locations::discover();
    let result = replace::set_preference(enable).and_then(|()| replace::sync(&locations, edition));
    match result {
        Ok(replace::ReplaceState::Active) => {
            if !quiet {
                println!(
                    "Built-in Windows apps now open the installed Lite apps, including from old shortcuts."
                );
            }
            0
        }
        Ok(replace::ReplaceState::Pending) => {
            if !quiet {
                println!(
                    "Built-in app replacement is on and will take effect when a supported Lite app is installed."
                );
            }
            0
        }
        Ok(replace::ReplaceState::Disabled) => {
            if !quiet {
                println!("Built-in Windows apps open normally again.");
            }
            0
        }
        Err(error) => cli_fail(
            title,
            &[format!("Could not change the built-in app replacement: {error}")],
            quiet,
            1,
        ),
    }
}

fn cli_update_source(title: &str, quiet: bool) -> i32 {
    let locations = install::Locations::discover();
    let target = locations.source_root();
    if !quiet {
        println!(
            "Downloading the latest source code from GitHub into {}...",
            target.display()
        );
    }
    match source::download_source(&target) {
        Ok(summary) => {
            if !quiet {
                println!(
                    "Done. Updated {} file{} ({:.1} MiB) in {}.",
                    summary.files,
                    plural(summary.files),
                    summary.bytes as f64 / (1024.0 * 1024.0),
                    target.display()
                );
            }
            0
        }
        Err(error) => cli_fail(
            title,
            &[format!("The source code download failed: {error}")],
            quiet,
            1,
        ),
    }
}

fn with_com(action: impl FnOnce() -> i32) -> i32 {
    let initialized = win::co_init();
    let code = action();
    if initialized {
        win::co_uninit();
    }
    code
}

fn run_cli(edition: Edition, payload: &'static [PayloadFile], title: &str, command: cli::Command) -> i32 {
    match command {
        cli::Command::Gui => {
            run_gui(edition, payload);
            0
        }
        cli::Command::Help => {
            print!("{}", cli::usage(edition));
            0
        }
        cli::Command::List => cli_list(edition),
        cli::Command::UpdateSource { quiet } => cli_update_source(title, quiet),
        cli::Command::Replace { enable, quiet } => cli_replace(title, edition, enable, quiet),
        cli::Command::Install {
            ids,
            desktop,
            download_source,
            replace,
            quiet,
        } => match resolve_ids(&ids, edition) {
            Ok(selected) => with_com(|| {
                cli_install(
                    title,
                    edition,
                    payload,
                    selected,
                    desktop,
                    download_source,
                    replace,
                    quiet,
                )
            }),
            Err(errors) => cli_fail(title, &errors, quiet, 2),
        },
        cli::Command::InstallAll {
            desktop,
            download_source,
            replace,
            quiet,
        } => {
            let selected = apps::for_edition(edition);
            with_com(|| {
                cli_install(
                    title,
                    edition,
                    payload,
                    selected,
                    desktop,
                    download_source,
                    replace,
                    quiet,
                )
            })
        }
        cli::Command::Uninstall { ids, quiet } => match resolve_ids(&ids, edition) {
            Ok(selected) => with_com(|| cli_uninstall(title, edition, payload, selected, quiet)),
            Err(errors) => cli_fail(title, &errors, quiet, 2),
        },
        cli::Command::UninstallAll { quiet } => {
            let selected = apps::for_edition(edition);
            with_com(|| cli_uninstall(title, edition, payload, selected, quiet))
        }
    }
}

/// Entry point shared by the Windows 10 and Windows 11 installer binaries.
/// `payload` is the edition-specific embedded payload for this executable.
pub fn run(edition: Edition, payload: &'static [PayloadFile]) -> i32 {
    let title = app_title(edition);
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        run_gui(edition, payload);
        return 0;
    }

    let quiet_requested = args.iter().any(|arg| arg == "--quiet" || arg == "-q");

    let command = match cli::parse(&args) {
        Ok(command) => command,
        Err(error) => {
            if quiet_requested {
                message_box_owner(
                    null_mut(),
                    &format!("{error}\n\n{}", cli::usage(edition)),
                    &title,
                    win::MB_OK | win::MB_ICONERROR,
                );
            } else {
                win::attach_console();
                eprintln!("Error: {error}\n\n{}", cli::usage(edition));
            }
            return 2;
        }
    };

    let quiet = matches!(
        &command,
        cli::Command::Install { quiet: true, .. }
            | cli::Command::InstallAll { quiet: true, .. }
            | cli::Command::Replace { quiet: true, .. }
            | cli::Command::Uninstall { quiet: true, .. }
            | cli::Command::UninstallAll { quiet: true, .. }
            | cli::Command::UpdateSource { quiet: true }
    );
    if !quiet {
        win::attach_console();
    }

    run_cli(edition, payload, &title, command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_fits_common_screen_work_areas() {
        let base_height = window_height_px(|value| value, 9);
        assert_eq!(base_height, 636);

        // Full HD at 100% and 125% keep the system DPI.
        assert_eq!(fit_dpi(96, 9, 1920, 1030), 96);
        assert_eq!(fit_dpi(120, 9, 1920, 1030), 120);

        // A 1366x768 display at 125% is too short for the normal size.
        let laptop = fit_dpi(120, 9, 1366, 728);
        assert!(laptop < 120);
        assert!(base_height * laptop as i32 / 96 <= 728 - 56 + 1);

        // Small netbook-sized work areas are scaled down as well.
        let small = fit_dpi(96, 9, 1024, 600);
        assert!(small < 96);
        assert!(base_height * small as i32 / 96 <= 600 - 56 + 1);
    }
}

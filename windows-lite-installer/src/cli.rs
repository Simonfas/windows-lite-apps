use crate::apps::{self, Edition};

/// Parsed command-line action.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// No arguments: open the interactive window.
    Gui,
    Help,
    List,
    Install {
        ids: Vec<String>,
        desktop: bool,
        download_source: bool,
        replace: Option<bool>,
        quiet: bool,
    },
    InstallAll {
        desktop: bool,
        download_source: bool,
        replace: Option<bool>,
        quiet: bool,
    },
    Replace {
        enable: bool,
        quiet: bool,
    },
    Uninstall {
        ids: Vec<String>,
        quiet: bool,
    },
    UninstallAll {
        quiet: bool,
    },
    UpdateSource {
        quiet: bool,
    },
}

pub fn usage(edition: Edition) -> String {
    let ids = apps::for_edition(edition)
        .iter()
        .map(|app| app.id)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r#"Windows Lite Apps Installer ({label})

Usage:
  {helper}
      Open the interactive installer window.
  {helper} --install <id>[,<id>...] [--desktop] [--no-source] [--replace|--no-replace] [--quiet]
      Install the listed applications for the current user.
  {helper} --install-all [--desktop] [--no-source] [--replace|--no-replace] [--quiet]
      Install every application included in this {label} installer.
  {helper} --replace [--quiet]
      Open the matching Lite apps when the built-in Windows apps are launched
      from shortcuts, Explorer or Start-Process.
  {helper} --no-replace [--quiet]
      Restore the original Windows apps without uninstalling anything.
  {helper} --update-source [--quiet]
      Download the latest source code from GitHub into
      Documents\windows-lite-apps without installing any applications.
  {helper} --uninstall <id>[,<id>...] [--quiet]
      Remove the listed applications, their shortcuts and Apps & Features entries.
  {helper} --uninstall-all [--quiet]
      Remove every application installed by this {label} installer.
  {helper} --list
      Show application IDs, versions and installation status.
  {helper} --help
      Show this help text.

Options:
  --desktop     Also create Desktop shortcuts for installed applications.
  --no-source   Skip the default GitHub source download during installation.
  --replace     Enable built-in app replacement (optional with an install).
  --no-replace  Disable it and restore the original Windows apps.
  --quiet       No console output. Errors and warnings are shown in a message box.

Applications in this installer:
  {ids}

Built-in app replacement:
  The installer window has a matching checkbox. When enabled, launches of
  notepad.exe, mspaint.exe, calc.exe, win32calc.exe, taskmgr.exe,
  SnippingTool.exe, ScreenSketch.exe, StickyNotes.exe, Time.exe, Photos.exe
  and explorer.exe through the shell (old shortcuts, Explorer or
  Start-Process) open the installed Lite app instead. This is per-user and
  needs no administrator rights. It does not change protected file
  associations, Start menu tiles for Store apps, or direct CreateProcess
  launches (such as typing notepad in cmd.exe or running notepad.exe directly
  in PowerShell). The choice is remembered between installs; --no-replace or
  unchecking the box restores the original apps. Uninstalling every Lite app
  also restores them.

Source code:
  By default an install also downloads the newest files from
  https://github.com/Simonfas/windows-lite-apps/tree/main into
  Documents\windows-lite-apps. Existing files are overwritten with the latest
  versions. A network failure is reported as a warning and does not undo the
  application installation. The installer window has a matching checkbox.

Exit codes:
  0  Success (installs still succeed if only source download or replacement warns)
  1  One or more install, uninstall, replacement or source update operations failed
  2  Invalid command line or an application ID that is not in this installer
"#,
        label = edition.label(),
        helper = edition.helper_name(),
    )
}

fn parse_ids(value: &str) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    for part in value.split(',') {
        let id = part.trim();
        if id.is_empty() {
            continue;
        }
        if !ids.iter().any(|existing| existing == id) {
            ids.push(id.to_owned());
        }
    }
    if ids.is_empty() {
        return Err("Expected one or more comma-separated application IDs.".into());
    }
    Ok(ids)
}

enum Action {
    Install(Vec<String>),
    InstallAll,
    Uninstall(Vec<String>),
    UninstallAll,
    UpdateSource,
    List,
    Help,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Ok(Command::Gui);
    }

    let mut quiet = false;
    let mut desktop = false;
    let mut download_source = true;
    let mut source_specified = false;
    let mut replace: Option<bool> = None;
    let mut action: Option<Action> = None;
    let mut index = 0usize;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--quiet" | "-q" => quiet = true,
            "--desktop" => desktop = true,
            "--source" => {
                download_source = true;
                source_specified = true;
            }
            "--no-source" => {
                download_source = false;
                source_specified = true;
            }
            "--replace" => replace = Some(true),
            "--no-replace" => replace = Some(false),
            "--help" | "-h" | "/?" => action = Some(Action::Help),
            "--list" => set_action(&mut action, Action::List)?,
            "--install-all" => set_action(&mut action, Action::InstallAll)?,
            "--uninstall-all" => set_action(&mut action, Action::UninstallAll)?,
            "--update-source" => set_action(&mut action, Action::UpdateSource)?,
            "--install" | "--uninstall" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!(
                        "{arg} requires a comma-separated list of application IDs."
                    ));
                };
                let ids = parse_ids(value)?;
                if arg == "--install" {
                    set_action(&mut action, Action::Install(ids))?;
                } else {
                    set_action(&mut action, Action::Uninstall(ids))?;
                }
            }
            other => return Err(format!("Unknown option: {other}")),
        }
        index += 1;
    }

    // --replace and --no-replace work as flags for an install action, or on
    // their own as an action that applies the setting to the installed apps.
    let action = match action {
        Some(action) => action,
        None => match replace {
            Some(enable) => return Ok(Command::Replace { enable, quiet }),
            None => return Err("No action specified.".to_string()),
        },
    };
    let installs = matches!(action, Action::Install(_) | Action::InstallAll);
    if desktop && !installs {
        return Err("--desktop can only be used when installing.".into());
    }
    if source_specified && !installs {
        return Err("--source and --no-source can only be used when installing.".into());
    }
    if replace.is_some() && !installs {
        return Err(
            "--replace and --no-replace can only be used with an install action or on their own."
                .into(),
        );
    }

    match action {
        Action::Help => Ok(Command::Help),
        Action::List => Ok(Command::List),
        Action::UpdateSource => Ok(Command::UpdateSource { quiet }),
        Action::Install(ids) => Ok(Command::Install {
            ids,
            desktop,
            download_source,
            replace,
            quiet,
        }),
        Action::InstallAll => Ok(Command::InstallAll {
            desktop,
            download_source,
            replace,
            quiet,
        }),
        Action::Uninstall(ids) => Ok(Command::Uninstall { ids, quiet }),
        Action::UninstallAll => Ok(Command::UninstallAll { quiet }),
    }
}

fn set_action(slot: &mut Option<Action>, action: Action) -> Result<(), String> {
    if slot.is_some() {
        return Err("Specify only one action (--install, --install-all, --uninstall, --uninstall-all, --update-source, --list or --help).".into());
    }
    *slot = Some(action);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn empty_arguments_open_the_gui() {
        assert_eq!(parse(&[]).unwrap(), Command::Gui);
    }

    #[test]
    fn install_parses_ids_and_flags() {
        assert_eq!(
            parse(&args(&[
                "--install",
                "calculator,paint-lite",
                "--desktop",
                "--quiet"
            ]))
            .unwrap(),
            Command::Install {
                ids: vec!["calculator".into(), "paint-lite".into()],
                desktop: true,
                download_source: true,
                replace: None,
                quiet: true,
            }
        );
    }

    #[test]
    fn source_download_is_on_by_default_and_can_be_disabled() {
        assert_eq!(
            parse(&args(&["--install-all", "--quiet"])).unwrap(),
            Command::InstallAll {
                desktop: false,
                download_source: true,
                replace: None,
                quiet: true,
            }
        );
        assert_eq!(
            parse(&args(&["--install-all", "--no-source"])).unwrap(),
            Command::InstallAll {
                desktop: false,
                download_source: false,
                replace: None,
                quiet: false,
            }
        );
        assert_eq!(
            parse(&args(&["--install", "time", "--source"])).unwrap(),
            Command::Install {
                ids: vec!["time".into()],
                desktop: false,
                download_source: true,
                replace: None,
                quiet: false,
            }
        );
    }

    #[test]
    fn replacement_works_as_an_install_flag_or_on_its_own() {
        assert_eq!(
            parse(&args(&["--install-all", "--replace"])).unwrap(),
            Command::InstallAll {
                desktop: false,
                download_source: true,
                replace: Some(true),
                quiet: false,
            }
        );
        assert_eq!(
            parse(&args(&["--install", "notepad-lite", "--no-replace", "--quiet"])).unwrap(),
            Command::Install {
                ids: vec!["notepad-lite".into()],
                desktop: false,
                download_source: true,
                replace: Some(false),
                quiet: true,
            }
        );
        assert_eq!(
            parse(&args(&["--replace"])).unwrap(),
            Command::Replace {
                enable: true,
                quiet: false,
            }
        );
        assert_eq!(
            parse(&args(&["--no-replace", "-q"])).unwrap(),
            Command::Replace {
                enable: false,
                quiet: true,
            }
        );
        assert!(parse(&args(&["--uninstall-all", "--replace"])).is_err());
        assert!(parse(&args(&["--update-source", "--no-replace"])).is_err());
    }

    #[test]
    fn uninstall_parses_ids() {
        assert_eq!(
            parse(&args(&["--uninstall", "calculator", "-q"])).unwrap(),
            Command::Uninstall {
                ids: vec!["calculator".into()],
                quiet: true
            }
        );
        assert_eq!(
            parse(&args(&["--uninstall-all"])).unwrap(),
            Command::UninstallAll { quiet: false }
        );
    }

    #[test]
    fn duplicate_ids_are_removed_and_blank_parts_ignored() {
        assert_eq!(
            parse(&args(&["--install", "time, time,,calculator"])).unwrap(),
            Command::Install {
                ids: vec!["time".into(), "calculator".into()],
                desktop: false,
                download_source: true,
                replace: None,
                quiet: false
            }
        );
    }

    #[test]
    fn list_help_and_source_update_are_recognized() {
        assert_eq!(parse(&args(&["--list"])).unwrap(), Command::List);
        assert_eq!(parse(&args(&["--help"])).unwrap(), Command::Help);
        assert_eq!(
            parse(&args(&["--update-source", "-q"])).unwrap(),
            Command::UpdateSource { quiet: true }
        );
        assert_eq!(
            parse(&args(&["--update-source"])).unwrap(),
            Command::UpdateSource { quiet: false }
        );
    }

    #[test]
    fn invalid_combinations_are_rejected() {
        assert!(parse(&args(&["--install"])).is_err());
        assert!(parse(&args(&["--install", ","])).is_err());
        assert!(parse(&args(&["--install", "calculator", "--uninstall-all"])).is_err());
        assert!(parse(&args(&["--uninstall", "calculator", "--desktop"])).is_err());
        assert!(parse(&args(&["--uninstall", "calculator", "--no-source"])).is_err());
        assert!(parse(&args(&["--list", "--source"])).is_err());
        assert!(parse(&args(&["--bogus"])).is_err());
        assert!(parse(&args(&["--quiet"])).is_err());
    }

    #[test]
    fn usage_lists_only_the_selected_edition() {
        let win10 = usage(Edition::Win10);
        assert!(win10.contains("WindowsLiteInstaller10.exe"));
        assert!(win10.contains("notepad-lite-10"));
        assert!(win10.contains("task-manager-lite-10"));
        assert!(!win10.contains("notepad-lite,"));
        assert!(!win10.contains("task-manager-lite,"));
        assert!(win10.contains("--replace"));
        assert!(win10.contains("Built-in app replacement"));

        let win11 = usage(Edition::Win11);
        assert!(win11.contains("WindowsLiteInstaller11.exe"));
        assert!(win11.contains("notepad-lite,"));
        assert!(win11.contains("task-manager-lite,"));
        assert!(!win11.contains("notepad-lite-10"));
        assert!(!win11.contains("task-manager-lite-10"));
    }
}

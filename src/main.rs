const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/arch-cleaner",
    "arch-cleaner",
    env!("CARGO_PKG_VERSION"),
    "ARCH_CLEANER_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "arch-cleaner-linux-x86_64.tar.gz",
));

use colored::*;
use inquire::MultiSelect;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const JOURNAL_VACUUM_ARG: &str = "--vacuum-size=50M";

fn journal_vacuum_args() -> [&'static str; 2] {
    ["journalctl", JOURNAL_VACUUM_ARG]
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn get_dir_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

fn get_journal_usage() -> String {
    let output = Command::new("journalctl").arg("--disk-usage").output();

    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(pos) = text.find("take up ") {
            let rest = &text[pos + 8..];
            if let Some(end) = rest.find(" in the file system") {
                return rest[..end].trim().to_string();
            }
        }
        text.trim().to_string()
    } else {
        "0B".to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CleanupTask {
    PacmanYayCache,
    SystemdJournal,
    UserTrash,
    ThumbnailCache,
}

impl std::fmt::Display for CleanupTask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CleanupTask::PacmanYayCache => write!(f, "Pacman & Yay Cache"),
            CleanupTask::SystemdJournal => write!(f, "Systemd Journal Logs"),
            CleanupTask::UserTrash => write!(f, "User Trash"),
            CleanupTask::ThumbnailCache => write!(f, "Thumbnail Cache"),
        }
    }
}

fn print_cli_help() {
    println!(
        "{} v{} - Interactive System Cleanup Utility for Arch Linux",
        "arch-cleaner".purple().bold(),
        VERSION
    );
    println!("\nUsage: arch-cleaner [options]");
    println!("\nOptions:");
    println!("  update [-y|--yes]         Check for and install updates");
    println!("  version, -v, --version    Show version");
    println!("  help, -h, --help          Show help message");
}

fn handle_early_args() -> bool {
    let args: Vec<String> = env::args().collect();
    let Some(first) = args.get(1) else {
        return false;
    };
    let arg = first.to_lowercase();
    if arg == "--version" || arg == "-v" || arg == "version" || arg == "-version" {
        println!("arch-cleaner v{VERSION}");
        return true;
    }
    if arg == "--help" || arg == "-h" || arg == "help" {
        print_cli_help();
        return true;
    }
    if arg == "update" {
        let auto_yes = args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        if let Err(err) = koushin::run_update_cli(&UPDATE, auto_yes) {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
        return true;
    }
    false
}

fn clean_package_caches(yay_dir: &Path) {
    println!(
        "{}",
        "Cleaning Pacman & Yay package caches..."
            .bright_cyan()
            .bold()
    );
    let status = Command::new("sudo")
        .args(["sh", "-c", "rm -rf /var/cache/pacman/pkg/*"])
        .status();
    let _ = fs::remove_dir_all(yay_dir);
    let _ = fs::create_dir_all(yay_dir);
    if status.is_ok_and(|s| s.success()) {
        println!(
            "   {} {}",
            "•".cyan(),
            "Cleared pacman package cache (/var/cache/pacman/pkg)".bright_white()
        );
        println!(
            "   {} {}",
            "•".cyan(),
            "Cleared yay build cache (~/.cache/yay)".bright_white()
        );
        println!(
            "   {} {}\n",
            "✔".bright_green().bold(),
            "Package caches cleaned successfully".green()
        );
    }
}

fn parse_deleted_journal_line(line: &str) -> Option<String> {
    let filename = line
        .strip_prefix("Deleted archived journal ")?
        .split_whitespace()
        .next()?;
    let name = Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(filename);
    let short_name = if name.starts_with("system@") {
        "system.journal"
    } else if name.starts_with("user-") {
        "user.journal"
    } else {
        name
    };
    let size = line
        .split('(')
        .nth(1)
        .and_then(|s| s.strip_suffix(")."))
        .unwrap_or("");
    Some(format!("{short_name} ({size})"))
}

fn parse_freed_journal_line(line: &str) -> Option<String> {
    if !line.contains("freed") || line.contains("freed 0B") {
        return None;
    }
    let rest = line.split_once("freed ")?.1;
    let end = rest.find(" of archived")?;
    Some(rest[..end].trim().to_string())
}

fn clean_systemd_journal() {
    println!(
        "{}",
        "Rotating and vacuuming systemd journal logs..."
            .bright_cyan()
            .bold()
    );
    let _ = Command::new("sudo")
        .args(["journalctl", "--rotate"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let Ok(out) = Command::new("sudo").args(journal_vacuum_args()).output() else {
        println!();
        return;
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut freed_total = String::new();
    for line in stdout.lines().map(str::trim) {
        if let Some(file_info) = parse_deleted_journal_line(line) {
            println!(
                "   {} Deleted archived log: {}",
                "•".cyan(),
                file_info.yellow()
            );
        } else if let Some(freed) = parse_freed_journal_line(line) {
            freed_total = freed;
        }
    }
    if freed_total.is_empty() {
        println!(
            "   {} {}",
            "✔".bright_green().bold(),
            "Journal logs are at baseline (no archived logs to purge)".dimmed()
        );
    } else {
        println!(
            "   {} {}",
            "✔".bright_green().bold(),
            format!("Freed {freed_total} of journal logs").bright_green()
        );
    }
    println!();
}

fn clean_dir_contents(label: &str, done_msg: &str, dirs: &[PathBuf]) {
    println!("{}", label.bright_cyan().bold());
    for dir in dirs {
        let _ = fs::remove_dir_all(dir);
        let _ = fs::create_dir_all(dir);
    }
    println!("   {} {}\n", "✔".bright_green().bold(), done_msg.green());
}

fn scan_and_prompt(
    pacman_dir: &Path,
    yay_dir: &Path,
    trash_dir: &Path,
    thumb_dir: &Path,
) -> Vec<CleanupTask> {
    println!("{}", "Scanning disk usage...".yellow());
    let ((pacman_size, yay_size), (trash_size, (thumb_size, journal_usage))) = rayon::join(
        || rayon::join(|| get_dir_size(pacman_dir), || get_dir_size(yay_dir)),
        || {
            rayon::join(
                || get_dir_size(trash_dir),
                || rayon::join(|| get_dir_size(thumb_dir), get_journal_usage),
            )
        },
    );
    let opt1 = format!(
        "1. Pacman & Yay Cache ({}/pacman, {}/yay)",
        format_bytes(pacman_size),
        format_bytes(yay_size)
    );
    let opt2 = format!("2. Systemd Journal Logs ({journal_usage})");
    let opt3 = format!("3. Empty User Trash ({})", format_bytes(trash_size));
    let opt4 = format!("4. Thumbnail Cache ({})", format_bytes(thumb_size));
    let options = [
        (&opt1, CleanupTask::PacmanYayCache),
        (&opt2, CleanupTask::SystemdJournal),
        (&opt3, CleanupTask::UserTrash),
        (&opt4, CleanupTask::ThumbnailCache),
    ];
    let labels: Vec<&String> = options.iter().map(|o| o.0).collect();
    let Ok(choices) = MultiSelect::new("Select items to clean:", labels)
        .with_default(&[0, 1, 2])
        .prompt()
    else {
        println!("{}", "Cleanup cancelled.".yellow());
        return Vec::new();
    };
    options
        .iter()
        .filter(|(label, _)| choices.contains(label))
        .map(|(_, task)| *task)
        .collect()
}

fn main() {
    if handle_early_args() {
        return;
    }
    let update_rx = koushin::spawn_background_check(&UPDATE);
    println!(
        "{}",
        "=========================================".magenta().bold()
    );
    println!(
        "{}",
        format!("   Interactive System Cleanup Utility v{VERSION}")
            .cyan()
            .bold()
    );
    println!(
        "{}\n",
        "=========================================".magenta().bold()
    );
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/paisen".to_string());
    let home_path = PathBuf::from(&home);
    let pacman_dir = Path::new("/var/cache/pacman/pkg");
    let yay_dir = home_path.join(".cache/yay");
    let trash_dir = home_path.join(".local/share/Trash");
    let thumb_dir = home_path.join(".cache/thumbnails");
    let tasks = scan_and_prompt(pacman_dir, &yay_dir, &trash_dir, &thumb_dir);
    if tasks.is_empty() {
        println!("{}", "No items selected. Exiting.".yellow());
        return;
    }
    println!("\n{}", "Starting selected cleanup...".cyan().bold());
    println!("-----------------------------------------");
    for task in tasks {
        match task {
            CleanupTask::PacmanYayCache => clean_package_caches(&yay_dir),
            CleanupTask::SystemdJournal => clean_systemd_journal(),
            CleanupTask::UserTrash => clean_dir_contents(
                "Emptying user trash...",
                "User trash emptied",
                &[trash_dir.join("files"), trash_dir.join("info")],
            ),
            CleanupTask::ThumbnailCache => clean_dir_contents(
                "Clearing thumbnail cache...",
                "Thumbnail cache cleared",
                std::slice::from_ref(&thumb_dir),
            ),
        }
    }
    println!("-----------------------------------------");
    println!(
        "{}",
        "✔ Selected cleanup completed successfully!".green().bold()
    );
    koushin::report_if_ready(&UPDATE, update_rx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_vacuum_enforces_50m_size_cap() {
        let args = journal_vacuum_args();
        assert_eq!(args, ["journalctl", "--vacuum-size=50M"]);
        assert!(!args.iter().any(|a| a.starts_with("--vacuum-time")));
    }

    #[test]
    fn parses_archived_journal_output() {
        let line = "Deleted archived journal /var/log/journal/abc/system@123.journal (24.0M).";
        assert_eq!(
            parse_deleted_journal_line(line).as_deref(),
            Some("system.journal (24.0M)")
        );
        let freed = "Vacuuming done, freed 24.0M of archived journals from /var/log/journal.";
        assert_eq!(parse_freed_journal_line(freed).as_deref(), Some("24.0M"));
        let zero = "Vacuuming done, freed 0B of archived journals from /var/log/journal.";
        assert_eq!(parse_freed_journal_line(zero), None);
    }
}

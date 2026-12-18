use anyhow::{Context, Result};
use chrono::Local;
use colored::*;
use dialoguer::{theme::ColorfulTheme, Select};
use indicatif::{ProgressBar, ProgressStyle};
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;
use sysinfo::System;
use which::which;

mod artifacts;
mod upsync;

const TAOBAO_REGISTRY: &str = "https://registry.npmmirror.com";

#[derive(Debug, Clone, Copy)]
enum IosPolicyProfileSelection {
    Full,
    IosInternalFull,
    IosExternalBeta,
}

impl IosPolicyProfileSelection {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::IosInternalFull => "ios_internal_full",
            Self::IosExternalBeta => "ios_external_beta",
        }
    }
}

fn prompt_ios_policy_profile(action: &str) -> Result<Option<IosPolicyProfileSelection>> {
    let selections = &[
        "✅ full（默认：无限制）",
        "🧪 ios_internal_full（内部：全功能，默认禁用启动更新检查）",
        "🚦 ios_external_beta（外测：review-safe 默认裁剪，可被导入覆盖解锁）",
        "🔙 返回 (Back)",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(format!("{}：选择 iOS Policy Profile", action))
        .default(0)
        .items(&selections[..])
        .interact()?;

    match selection {
        0 => Ok(Some(IosPolicyProfileSelection::Full)),
        1 => Ok(Some(IosPolicyProfileSelection::IosInternalFull)),
        2 => Ok(Some(IosPolicyProfileSelection::IosExternalBeta)),
        _ => Ok(None),
    }
}

// 日志辅助函数
fn log_info(msg: &str) {
    let time = Local::now().format("%H:%M:%S").to_string();
    println!(
        "{} {} {}",
        format!("[{}]", time).dimmed(),
        "INFO".cyan().bold(),
        msg
    );
}

fn log_success(msg: &str) {
    let time = Local::now().format("%H:%M:%S").to_string();
    println!(
        "{} {} {}",
        format!("[{}]", time).dimmed(),
        "SUCCESS".green().bold(),
        msg
    );
}

fn log_warn(msg: &str) {
    let time = Local::now().format("%H:%M:%S").to_string();
    println!(
        "{} {} {}",
        format!("[{}]", time).dimmed(),
        "WARN".yellow().bold(),
        msg
    );
}

fn log_error(msg: &str) {
    let time = Local::now().format("%H:%M:%S").to_string();
    println!(
        "{} {} {}",
        format!("[{}]", time).dimmed(),
        "ERROR".red().bold(),
        msg
    );
}

fn main() -> Result<()> {
    let cli_args: Vec<String> = env::args().skip(1).collect();
    if !cli_args.is_empty() {
        if let Err(error) = run_cli_command(&cli_args) {
            eprintln!("ERROR: {:#}", error);
            std::process::exit(1);
        }
        return Ok(());
    }

    clear_terminal();
    print_banner();

    // 使用 match 捕获 run_app 的结果，防止直接 panic 或退出导致闪退
    match run_app() {
        Ok(_) => Ok(()),
        Err(e) => {
            handle_error(e);
            Ok(())
        }
    }
}

fn run_cli_command(args: &[String]) -> Result<()> {
    match args {
        [command, subcommand, rest @ ..] if command == "upsync" && subcommand == "analyze" => {
            upsync::run_upsync_analyze_cli(rest)
        }
        [flag] if flag == "--help" || flag == "-h" => {
            print_cli_help();
            Ok(())
        }
        _ => {
            print_cli_help();
            Err(anyhow::anyhow!("Unsupported command: {}", args.join(" ")))
        }
    }
}

fn print_cli_help() {
    println!("FasTools CLI");
    println!();
    println!("Usage:");
    println!("  fastools upsync analyze [options]");
    println!();
    println!("Run `fastools upsync analyze --help` for detailed options.");
}

fn handle_error(e: anyhow::Error) {
    println!();
    println!(
        "{}",
        "┌──────────────────────────────────────────────────────┐"
            .red()
            .bold()
    );
    println!(
        "{} {:^52} {}",
        "│".red().bold(),
        "🛑 启动器发生错误 (Launcher Error) 🛑".white().bold(),
        "│".red().bold()
    );
    println!(
        "{}",
        "└──────────────────────────────────────────────────────┘"
            .red()
            .bold()
    );
    println!();
    log_error(&format!("错误详情: {:?}", e));
    println!();
    pause();
    std::process::exit(1);
}

fn run_app() -> Result<()> {
    // 1. 环境自检
    step_header(1, 3, "环境自检", "Environment Check");
    check_environment()?;

    // 2. 依赖管理
    step_header(2, 3, "依赖管理", "Dependencies Management");
    check_and_install_dependencies()?;

    // 3. 启动菜单
    step_header(3, 3, "启动菜单", "Main Menu");
    loop {
        if !show_menu()? {
            break;
        }
    }

    Ok(())
}

fn print_banner() {
    let banner_lines = [
        r#"████████╗ █████╗ ██╗   ██╗██████╗ ██╗████████╗ █████╗ ██╗   ██╗███████╗██████╗ ███╗   ██╗"#,
        r#"╚══██╔══╝██╔══██╗██║   ██║██╔══██╗██║╚══██╔══╝██╔══██╗██║   ██║██╔════╝██╔══██╗████╗  ██║"#,
        r#"   ██║   ███████║██║   ██║██████╔╝██║   ██║   ███████║██║   ██║█████╗  ██████╔╝██╔██╗ ██║"#,
        r#"   ██║   ██╔══██║██║   ██║██╔══██╗██║   ██║   ██╔══██║╚██╗ ██╔╝██╔══╝  ██╔══██╗██║╚██╗██║"#,
        r#"   ██║   ██║  ██║╚██████╔╝██║  ██║██║   ██║   ██║  ██║ ╚████╔╝ ███████╗██║  ██║██║ ╚████║"#,
        r#"   ╚═╝   ╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝╚═╝   ╚═╝   ╚═╝  ╚═╝  ╚═══╝  ╚══════╝╚═╝  ╚═╝╚═╝  ╚═══╝"#,
    ];

    // 渐变色配置 (R, G, B) - 从亮青色过渡到深青色，营造光影立体感
    let colors = [
        (80, 255, 255),
        (60, 235, 255),
        (40, 215, 255),
        (20, 195, 255),
        (0, 175, 255),
        (0, 155, 255),
    ];

    println!();
    for (i, line) in banner_lines.iter().enumerate() {
        let (r, g, b) = colors.get(i).unwrap_or(&(0, 255, 255));
        println!("{}", line.truecolor(*r, *g, *b).bold());
    }

    println!();
    println!(
        "{}",
        "        >>> FasTools (TauriTavern Manager) <<<        "
            .truecolor(220, 220, 220)
            .bold()
    );
    println!(
        "{}",
        "   -----------------------------------------------------   ".dimmed()
    );
    println!();
}

fn step_header(current: usize, total: usize, title: &str, subtitle: &str) {
    let bar_len = 20;
    let filled = (current as f64 / total as f64 * bar_len as f64) as usize;
    let bar = "█".repeat(filled) + &"░".repeat(bar_len - filled);

    println!();
    println!(
        "{} {} {} {} {} {}",
        "🔵".blue(),
        bar.blue().bold(),
        "".clear(),
        format!("{}/{}", current, total).bold(),
        title.white().bold(),
        format!("({})", subtitle).cyan()
    );
    println!("{}", "─".repeat(60).dimmed());
}

fn check_environment() -> Result<()> {
    log_info("正在进行环境自检...");

    // 检查 Node.js
    if which("node").is_err() {
        log_error("未找到 Node.js！");
        println!("请前往 https://nodejs.org/ 下载并安装（推荐 LTS 版本）。");
        println!("安装完成后，请重新运行此启动器。");
        pause();
        std::process::exit(1);
    } else {
        log_success("Node.js 已安装");
    }

    // 检查 Rust (cargo)
    if which("cargo").is_err() {
        log_error("未找到 Rust (cargo)！");
        println!("Tauri 需要 Rust 环境。请前往 https://rustup.rs/ 安装。");
        pause();
        std::process::exit(1);
    } else {
        log_success("Rust (cargo) 已安装");
    }

    // 检查 pnpm
    if which("pnpm").is_err() {
        log_warn("未找到 pnpm，尝试通过 npm 安装...");
        install_pnpm()?;
    } else {
        log_success("pnpm 已安装");
    }

    log_success("环境检查通过！");
    println!();
    Ok(())
}

fn install_pnpm() -> Result<()> {
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
            .template("{spinner:.green} {msg}")?,
    );
    spinner.set_message("正在安装 pnpm...");
    spinner.enable_steady_tick(Duration::from_millis(100));

    let status = Command::new("npm")
        .args(["install", "-g", "pnpm", "--registry", TAOBAO_REGISTRY])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("执行 npm install -g pnpm 失败")?;

    spinner.finish_and_clear();

    if status.success() {
        log_success("pnpm 安装成功！");
        Ok(())
    } else {
        log_error("pnpm 安装失败！");
        println!("请尝试手动运行: npm install -g pnpm --registry=https://registry.npmmirror.com");
        Err(anyhow::anyhow!("pnpm 安装失败"))
    }
}

fn check_and_install_dependencies() -> Result<()> {
    let mut root_dir = env::current_dir()?;
    if !root_dir.join("package.json").exists() && root_dir.join("../package.json").exists() {
        root_dir.pop();
        env::set_current_dir(&root_dir)?;
    }

    if !Path::new("package.json").exists() {
        return Err(anyhow::anyhow!("无法找到项目根目录 (未发现 package.json)"));
    }

    // 检查 node_modules
    if !Path::new("node_modules").exists() {
        log_warn("检测到依赖缺失，准备安装...");

        if which("npm").is_ok() {
            log_info("设置 npm 镜像源为淘宝源...");
            let _ = Command::new("npm")
                .args(["config", "set", "registry", TAOBAO_REGISTRY])
                .output();
        } else {
            log_warn("未检测到 npm，跳过镜像源配置");
        }

        let spinner = ProgressBar::new_spinner();
        spinner.set_style(
            ProgressStyle::default_spinner()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
                .template("{spinner:.green} {msg}")?,
        );
        spinner.set_message("正在安装依赖 (pnpm install)... 这可能需要一点时间");
        spinner.enable_steady_tick(Duration::from_millis(100));

        let status = run_sequential_attempts(&[
            ("pnpm", vec!["install"]),
            ("corepack", vec!["enable"]),
            ("corepack", vec!["pnpm", "install"]),
            ("npm", vec!["install"]),
        ])?;

        spinner.finish_and_clear();

        if status.success() {
            log_success("依赖安装完成！");
        } else {
            log_error("依赖安装失败！");
            println!("请尝试手动在终端运行 `pnpm install` 查看详细错误。");
            return Err(anyhow::anyhow!("依赖安装失败"));
        }
    } else {
        log_success("依赖已就绪");
    }
    println!();
    Ok(())
}

fn run_sequential_attempts(candidates: &[(&str, Vec<&str>)]) -> Result<ExitStatus> {
    let mut last_err: Option<anyhow::Error> = None;
    for (prog, args) in candidates {
        match Command::new(prog)
            .args(args)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
        {
            Ok(status) => {
                if *prog == "corepack" && args.as_slice() == ["enable"] && !status.success() {
                    continue;
                }
                return Ok(status);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                log_warn(&format!("未找到可执行程序：{}，尝试下一个方案...", prog));
                last_err = Some(e.into());
                continue;
            }
            Err(e) => {
                last_err = Some(e.into());
                continue;
            }
        }
    }
    Err(
        anyhow::anyhow!("未找到可用的包管理器或执行失败，请安装 pnpm 或 npm 后重试")
            .context(last_err.unwrap_or_else(|| anyhow::anyhow!("未知错误"))),
    )
}

fn show_menu() -> Result<bool> {
    let selections = &[
        "📱 启动 Android 开发模式 (Android Dev)",
        "🍎 启动 iOS 开发模式 (iOS Dev)",
        "🔨 构建移动版 (Mobile Build)",
        "⭐ 检查更新 (Git Pull)",
        "🗑️ 一键清理环境 (Clean Environment)",
        "🔧 开发环境诊断 (Development Diagnostics)",
        "🔙 退出",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("FasTools 工具箱")
        .default(0)
        .items(&selections[..])
        .interact()?;

    match selection {
        0 => {
            run_android_dev()?;
            Ok(true)
        }
        1 => {
            run_ios_dev()?;
            Ok(true)
        }
        2 => {
            show_build_menu()?;
            Ok(true)
        }
        3 => {
            update_repository()?;
            Ok(true)
        }
        4 => {
            clean_environment()?;
            Ok(true)
        }
        5 => {
            show_diagnostics_menu()?;
            Ok(true)
        }
        _ => Ok(false), // 退出
    }
}

fn run_android_dev() -> Result<()> {
    log_info("正在启动 Android 开发模式...");

    let status = run_sequential_attempts(&[
        ("pnpm", vec!["run", "android:dev"]),
        ("corepack", vec!["pnpm", "run", "android:dev"]),
        ("npm", vec!["run", "android:dev"]),
    ])?;

    if !status.success() {
        log_error("Android 开发模式启动失败");
        pause();
    }
    Ok(())
}

fn run_ios_dev() -> Result<()> {
    let Some(profile) = prompt_ios_policy_profile("iOS Dev")? else {
        return Ok(());
    };

    log_info(&format!(
        "正在启动 iOS 开发模式... (policy: {})",
        profile.as_str()
    ));

    let status = run_sequential_attempts(&[
        (
            "pnpm",
            vec!["run", "ios:dev:policy", "--", "--profile", profile.as_str()],
        ),
        (
            "corepack",
            vec![
                "pnpm",
                "run",
                "ios:dev:policy",
                "--",
                "--profile",
                profile.as_str(),
            ],
        ),
        (
            "npm",
            vec!["run", "ios:dev:policy", "--", "--profile", profile.as_str()],
        ),
    ])?;

    if !status.success() {
        log_error("iOS 开发模式启动失败");
        pause();
    }
    Ok(())
}

fn show_build_menu() -> Result<()> {
    loop {
        let selections = &[
            "🤖 构建 Android (CI ABI)",
            "🍎 构建 iOS (iOS Build)",
            "🔙 返回主菜单 (Back)",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("构建移动版 (Mobile Build)")
            .default(0)
            .items(&selections[..])
            .interact()?;

        match selection {
            0 => run_android_build_split_abi()?,
            1 => run_ios_build()?,
            _ => break,
        }
    }
    Ok(())
}

fn run_android_build_split_abi() -> Result<()> {
    log_info("正在构建 Android 生产版本 (CI ABI: arm64-v8a + armeabi-v7a)...");

    let status = run_sequential_attempts(&[
        (
            "pnpm",
            vec![
                "run",
                "android:build",
                "--verbose",
                "--apk",
                "--split-per-abi",
                "--target",
                "aarch64",
                "armv7",
            ],
        ),
        (
            "corepack",
            vec![
                "pnpm",
                "run",
                "android:build",
                "--verbose",
                "--apk",
                "--split-per-abi",
                "--target",
                "aarch64",
                "armv7",
            ],
        ),
        (
            "npm",
            vec![
                "run",
                "android:build",
                "--",
                "--verbose",
                "--apk",
                "--split-per-abi",
                "--target",
                "aarch64",
                "armv7",
            ],
        ),
    ])?;

    if status.success() {
        report_collected_artifacts(artifacts::BuildArtifactsKind::AndroidSplitApk)?;
        pause();
    } else {
        log_error("构建失败");
        pause();
    }
    Ok(())
}

fn run_ios_build() -> Result<()> {
    let Some(profile) = prompt_ios_policy_profile("iOS Build")? else {
        return Ok(());
    };

    log_info(&format!(
        "正在构建 iOS 生产版本... (policy: {})",
        profile.as_str()
    ));

    let status = run_sequential_attempts(&[
        (
            "pnpm",
            vec![
                "run",
                "ios:build:policy",
                "--",
                "--profile",
                profile.as_str(),
                "--verbose",
            ],
        ),
        (
            "corepack",
            vec![
                "pnpm",
                "run",
                "ios:build:policy",
                "--",
                "--profile",
                profile.as_str(),
                "--verbose",
            ],
        ),
        (
            "npm",
            vec![
                "run",
                "ios:build:policy",
                "--",
                "--profile",
                profile.as_str(),
                "--verbose",
            ],
        ),
    ])?;

    if status.success() {
        report_collected_artifacts(artifacts::BuildArtifactsKind::IosRelease {
            testflight: matches!(profile, IosPolicyProfileSelection::IosExternalBeta),
        })?;
        pause();
    } else {
        log_error("构建失败");
        pause();
    }
    Ok(())
}

fn report_collected_artifacts(kind: artifacts::BuildArtifactsKind) -> Result<()> {
    let artifacts = artifacts::collect(Path::new("."), kind)?;
    log_success("构建成功！发行产物已归集到 release/");
    for artifact in artifacts {
        println!("  - {}", artifact.destination().display());
    }
    Ok(())
}

fn clean_environment() -> Result<()> {
    log_warn("正在清理环境...");

    // 删除 node_modules
    if Path::new("node_modules").exists() {
        print!("  正在删除 node_modules... ");
        match fs::remove_dir_all("node_modules") {
            Ok(_) => println!("{}", "✅".green()),
            Err(e) => {
                println!("{}", "❌".red());
                println!("  删除失败: {}", e);
            }
        }
    } else {
        log_info("node_modules 不存在，跳过。");
    }

    // 删除 src-tauri/target
    if Path::new("src-tauri/target").exists() {
        print!("  正在删除 src-tauri/target... ");
        match fs::remove_dir_all("src-tauri/target") {
            Ok(_) => println!("{}", "✅".green()),
            Err(e) => {
                println!("{}", "❌".red());
                println!("  删除失败: {}", e);
            }
        }
    } else {
        log_info("src-tauri/target 不存在，跳过。");
    }

    // 清理后需要重新安装依赖
    log_info("清理完成，正在重新安装依赖...");
    check_and_install_dependencies()?;

    pause();
    Ok(())
}

fn update_repository() -> Result<()> {
    log_info("正在检查更新...");

    if !Path::new(".git").exists() {
        log_warn("当前目录不是 Git 仓库，无法自动更新。");
        pause();
        return Ok(());
    }

    let status = Command::new("git").args(["pull"]).status();

    match status {
        Ok(s) => {
            if s.success() {
                log_success("更新成功！");
            } else {
                log_error("更新失败，请检查网络或 Git 状态。");
            }
        }
        Err(_) => {
            log_error("未找到 git 命令，请先安装 Git。");
        }
    }
    pause();
    Ok(())
}

fn pause() {
    println!("\n按回车键继续...");
    let _ = std::io::stdin().read_line(&mut String::new());
}

fn clear_terminal() {
    print!("\x1B[2J\x1B[1;1H");
}

fn show_diagnostics_menu() -> Result<()> {
    loop {
        let selections = &[
            "ℹ️ 系统环境信息 (System Info)",
            "⚙️ 查看配置文件 (Inspect Config)",
            "🔙 返回主菜单 (Back)",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("开发环境诊断")
            .default(0)
            .items(&selections[..])
            .interact()?;

        match selection {
            0 => sys_info()?,
            1 => inspect_config()?,
            _ => break,
        }
    }
    Ok(())
}

fn inspect_config() -> Result<()> {
    log_info("正在读取 Tauri 配置文件...");

    let config_path = if Path::new("src-tauri/crates/tauritavern/tauri.conf.json").exists() {
        Path::new("src-tauri/crates/tauritavern/tauri.conf.json").to_path_buf()
    } else if Path::new("../src-tauri/crates/tauritavern/tauri.conf.json").exists() {
        Path::new("../src-tauri/crates/tauritavern/tauri.conf.json").to_path_buf()
    } else {
        log_warn("未找到 tauri.conf.json 配置文件。");
        pause();
        return Ok(());
    };

    let content = fs::read_to_string(&config_path)?;
    let json: serde_json::Value =
        serde_json::from_str(&content).context("解析 tauri.conf.json 失败")?;

    println!();
    println!("{}", "--- Tauri 配置概览 ---".cyan().bold());

    if let Some(name) = json.get("productName").and_then(|v| v.as_str()) {
        println!("📦 产品名称:   {}", name.green());
    }
    if let Some(version) = json.get("version").and_then(|v| v.as_str()) {
        println!("🔖 版本号:     {}", version.yellow());
    }
    if let Some(id) = json.get("identifier").and_then(|v| v.as_str()) {
        println!("🆔 包名:       {}", id);
    }

    // Build config
    if let Some(build) = json.get("build") {
        if let Some(dist) = build.get("frontendDist").and_then(|v| v.as_str()) {
            println!("📂 前端输出:   {}", dist);
        }
        if let Some(dev) = build.get("devUrl").and_then(|v| v.as_str()) {
            println!("🌐 开发地址:   {}", dev);
        }
    }

    println!();
    log_success(&format!("配置文件路径: {:?}", config_path));

    pause();
    Ok(())
}

fn get_tool_version(tool: &str) -> String {
    match Command::new(tool).arg("--version").output() {
        Ok(output) => {
            if output.status.success() {
                String::from_utf8_lossy(&output.stdout).trim().to_string()
            } else {
                "Unknown".to_string()
            }
        }
        Err(_) => "Not Found".to_string(),
    }
}

fn sys_info() -> Result<()> {
    log_info("正在获取系统信息...");
    let mut sys = System::new();
    sys.refresh_cpu_all();
    sys.refresh_memory();

    println!();
    println!("{}", "--- 系统概览 ---".cyan().bold());
    println!(
        "🖥️ 系统:       {} {}",
        System::name().unwrap_or("Unknown".into()),
        System::os_version().unwrap_or("".into())
    );
    println!(
        "⚙️ 内核:       {}",
        System::kernel_version().unwrap_or("Unknown".into())
    );
    println!(
        "🏠 主机名:     {}",
        System::host_name().unwrap_or("Unknown".into())
    );

    let used_mem = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
    let total_mem = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
    println!("💾 内存:       {:.2} GB / {:.2} GB", used_mem, total_mem);

    let cpus = sys.cpus();
    if !cpus.is_empty() {
        println!("🧠 CPU:        {} ({} 核心)", cpus[0].brand(), cpus.len());
    }

    println!();
    println!("{}", "--- 开发环境 ---".cyan().bold());
    println!("Node.js:    {}", get_tool_version("node"));
    println!("pnpm:       {}", get_tool_version("pnpm"));
    println!("Cargo:      {}", get_tool_version("cargo"));
    println!("Git:        {}", get_tool_version("git"));

    println!();
    pause();
    Ok(())
}

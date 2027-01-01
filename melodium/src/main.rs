use clap::{Arg, ArgAction, Command, Parser, Subcommand};
use colored::Colorize;
use core::convert::TryFrom;
use melodium::*;
use melodium_common::{
    descriptor::{Collection, DataType, Entry, Identifier, LoadingResult, Status, Treatment},
    executive::Value,
};
use melodium_lang::{
    semantic::{NoneDeclarativeElement, Value as SemanticValue},
    text::{get_words, Value as TextValue},
};
use std::{collections::HashMap, sync::RwLock};
use std::{collections::HashSet, sync::Arc};
use std::{net::IpAddr, path::PathBuf};

#[derive(clap::ValueEnum, Clone, Copy, Debug)]
enum DebugLevelArg {
    None,
    Basic,
    Detailed,
}

impl From<DebugLevelArg> for melodium_engine::debug::DebugLevel {
    fn from(value: DebugLevelArg) -> Self {
        match value {
            DebugLevelArg::None => melodium_engine::debug::DebugLevel::None,
            DebugLevelArg::Basic => melodium_engine::debug::DebugLevel::Basic,
            DebugLevelArg::Detailed => melodium_engine::debug::DebugLevel::Detailed,
        }
    }
}

#[derive(Parser, Debug)]
#[clap(author, version, about)]
struct Cli {
    #[clap(value_parser)]
    /// Program file to run (see `melodium run --help`)
    file: Option<String>,

    #[clap(value_parser, allow_hyphen_values(true), value_name = "ARGUMENTS")]
    /// Arguments to pass to program (see `melodium run --help`)
    file_args: Vec<String>,

    #[clap(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Args, Debug)]
/// Run given program, with optional arguments
struct Run {
    #[clap(long)]
    /// Path to use for packages.
    path: Vec<String>,
    #[clap(long, value_name = "IDENTIFIER")]
    /// Force identifier to be used as entrypoint.
    force_entry: Option<String>,
    #[clap(long)]
    /// Write logs to path.
    logs: Option<PathBuf>,
    #[clap(long)]
    /// Write debug to path.
    debug: Option<PathBuf>,
    #[clap(long, value_enum)]
    /// Debug event detail level to capture. If not set, defaults to `basic` when something
    /// will consume debug events (--debug path given, or --api-report enabled), `none`
    /// otherwise. `detailed` additionally captures the full value of every data
    /// transmission: safe only for small-scale local debugging, since for a Stream<byte>
    /// moving real data (a compiled binary, a tarball, ...) it duplicates the entire data
    /// volume into debug events.
    debug_level: Option<DebugLevelArg>,
    #[clap(long, default_value_t = false)]
    /// Whether to report execution to API, requires API token to be set in environment variable `MELODIUM_API_TOKEN`. Also requires API URL to be set in environment variable `MELODIUM_API_URL` if different from `https://api.melodium.tech/0.1`.
    api_report: bool,
    #[clap(long, default_value_t = false)]
    /// If --api-report is enabled, do not report status.
    api_report_disable_status: bool,
    #[clap(long, default_value_t = false)]
    /// If --api-report is enabled, do not report logs.
    api_report_disable_logs: bool,
    #[clap(long, default_value_t = false)]
    /// If --api-report is enabled, do not report the usage of the machine (CPU, memory, disk
    /// and network), otherwise sampled and reported on Linux, macOS
    /// and Windows.
    api_report_disable_metrics: bool,
    #[clap(long, default_value_t = false)]
    /// Parse the arguments according to the Mélodium syntax, applying types.
    parse_arguments: bool,
    #[clap(long, default_value_t = false)]
    /// Resolve the secrets given as parameters before running, to fail early if one cannot be resolved.
    check_secrets: bool,
    #[clap(value_parser)]
    /// Program file to run, can be either `.mel`, `Compo.toml` or `.jeu` file.
    file: Option<String>,
    #[clap(
        value_parser,
        allow_hyphen_values(true),
        value_name = "COMMAND ARGUMENTS"
    )]
    /// Arguments to pass to program, if COMMAND is not set it defaults to `main`.
    prog_args: Vec<String>,
}

#[derive(clap::Args, Debug)]
/// Check given program
struct Check {
    /// Check all elements in the required packages, ignoring entrypoint.
    #[clap(short, long, action)]
    all: bool,
    #[clap(long)]
    /// Path to look for packages.
    path: Vec<String>,
    #[clap(long, value_name = "IDENTIFIER")]
    /// Force identifier to be used as entrypoint.
    force_entry: Option<String>,
    #[clap(value_parser)]
    /// Program file to check, can be either `.mel`, `Compo.toml` or `.jeu` file.
    file: Option<String>,
    #[clap(value_parser, value_name = "COMMAND")]
    /// Entrypoint command to check (default to `main`).
    prog_cmd: Option<String>,
}

#[derive(clap::Args, Debug)]
/// Give information about program or package
struct Info {
    #[clap(long)]
    /// Path to look for packages.
    path: Vec<String>,
    #[clap(value_parser)]
    /// Program file, can be either `.mel`, `Compo.toml` or `.jeu` file.
    name: String,
}

#[cfg(feature = "fs")]
#[derive(clap::Args, Debug)]
/// Creates a new program
struct New {
    #[clap(short, long, allow_hyphen_values = true, default_value = "0.1.0")]
    /// Program version.
    version: String,
    #[clap(short, long, allow_hyphen_values = true)]
    /// Path where create new program, if a `.mel` file name is specified, a standalone file program is created, defaults to program name.
    path: Option<String>,
    #[clap(short, long, default_value_t, value_enum)]
    /// Template to use for new project.
    template: melodium::new::Template,
    #[clap(value_parser, allow_hyphen_values = true)]
    /// Program name.
    name: String,
}

#[cfg(not(feature = "fs"))]
#[derive(clap::Args, Debug)]
/// [Not available in this release] Creates a new program
struct New {}

#[cfg(feature = "distribution")]
#[derive(clap::Args, Debug)]
/// Makes engine available for distribution
struct Dist {
    #[clap(short, long)]
    /// IP to listen on.
    ip: Option<IpAddr>,
    #[clap(short, long)]
    /// Port to listen on.
    port: u16,
    #[clap(short, long, allow_hyphen_values = true)]
    /// Certificate chain to use for TLS encryption (PEM format).
    certificate: Option<String>,
    #[clap(short, long, allow_hyphen_values = true)]
    /// Key to use for TLS encryption (PKCS8 PEM format).
    key: Option<String>,
    #[clap(short, long)]
    /// Key expected to authenticate remote engine. Deprecated, as other local users can
    /// read arguments: use `--recv-key-file` or `MELODIUM_DIST_RECV_KEY` instead.
    recv_key: Option<uuid::Uuid>,
    #[clap(long)]
    /// File containing the key expected to authenticate remote engine. If neither the
    /// key nor its file are given, the key is read from `MELODIUM_DIST_RECV_KEY`.
    recv_key_file: Option<PathBuf>,
    #[clap(short, long)]
    /// Key to authenticate with remote engine. Deprecated, as other local users can
    /// read arguments: use `--send-key-file` or `MELODIUM_DIST_SEND_KEY` instead.
    send_key: Option<uuid::Uuid>,
    #[clap(long)]
    /// File containing the key to authenticate with remote engine. If neither the key
    /// nor its file are given, the key is read from `MELODIUM_DIST_SEND_KEY`.
    send_key_file: Option<PathBuf>,
    #[clap(long, action)]
    /// Listen localhost (if ip is not set), using embedded certificate.
    /// This certificate and its key are the same in every Mélodium binary, so any local
    /// process can present it: it only protects connections from other machines.
    localhost: bool,
    #[clap(long, action)]
    /// Disable TLS encryption: everything is sent readable, authentication keys included.
    /// Refused on addresses other than loopback ones, unless `--allow-plain-tcp` is given.
    disable_tls: bool,
    #[clap(long, action)]
    /// Allow `--disable-tls` on addresses other than loopback ones.
    allow_plain_tcp: bool,
    #[clap(long, default_value = None)]
    /// Time (in seconds) to wait for a distant engine to connect.
    wait: Option<u64>,
    #[clap(long, default_value = None)]
    /// Maximal duration (in seconds) for work to be made, what still runs 10 seconds later being stopped.
    duration: Option<u64>,
    #[clap(long)]
    /// Write logs to path.
    logs: Option<PathBuf>,
    #[clap(long)]
    /// Write debug to path.
    debug: Option<PathBuf>,
    #[clap(long, value_enum)]
    /// Debug event detail level to capture. If not set, defaults to `basic` when something
    /// will consume debug events (--debug path given, or --api-report enabled), `none`
    /// otherwise. `detailed` additionally captures the full value of every data
    /// transmission: safe only for small-scale local debugging, since for a Stream<byte>
    /// moving real data (a compiled binary, a tarball, ...) it duplicates the entire data
    /// volume into debug events.
    debug_level: Option<DebugLevelArg>,
    #[clap(long, default_value_t = false)]
    /// Whether to report execution to API, requires API token to be set in environment variable `MELODIUM_API_TOKEN`. Also requires API URL to be set in environment variable `MELODIUM_API_URL` if different from `https://api.melodium.tech/0.1`.
    api_report: bool,
    #[clap(long, default_value_t = false)]
    /// If --api-report is enabled, do not report status.
    api_report_disable_status: bool,
    #[clap(long, default_value_t = false)]
    /// If --api-report is enabled, do not report logs.
    api_report_disable_logs: bool,
    #[clap(long, default_value_t = false)]
    /// If --api-report is enabled, do not report the usage of the machine (CPU, memory, disk
    /// and network), otherwise sampled and reported on Linux, macOS
    /// and Windows.
    api_report_disable_metrics: bool,
}

#[cfg(not(feature = "distribution"))]
#[derive(clap::Args, Debug)]
/// [Not available in this release] Makes engine available for distribution
struct Dist {}

#[derive(Subcommand, Debug)]
/// Manage `.jeu` package files

enum Jeu {
    Build(JeuBuild),
    Extract(JeuExtract),
}

#[cfg(all(feature = "jeu", feature = "fs"))]
#[derive(clap::Args, Debug)]
/// Build a `.jeu` file from package on located in input directory
struct JeuBuild {
    #[clap(value_parser)]
    /// Mélodium package to build as `.jeu` data file
    package: String,
    #[clap(value_parser)]
    /// Output file, `.jeu` suffix is appended if not present
    jeu_file: String,
}

#[cfg(all(feature = "jeu", feature = "fs"))]
#[derive(clap::Args, Debug)]
/// Extract a `.jeu` file into designated directory
struct JeuExtract {
    #[clap(value_parser)]
    /// Input `.jeu` data file to extract as Mélodium package
    jeu_file: String,
    #[clap(value_parser)]
    /// Output location to extract in, directory is created if not existing
    output_location: String,
}

#[cfg(not(all(feature = "jeu", feature = "fs")))]
#[derive(clap::Args, Debug)]
/// [Not available in this release] Build a `.jeu` file from package on located in input directory
struct JeuBuild {}

#[cfg(not(all(feature = "jeu", feature = "fs")))]
#[derive(clap::Args, Debug)]
/// [Not available in this release] Extract a `.jeu` file into designated directory
struct JeuExtract {}

#[cfg(feature = "doc")]
#[derive(clap::Args, Debug)]
/// Generates documentation
struct Doc {
    #[clap(long)]
    /// Document every loaded package (default if none --file or --packages options are provided)
    full: bool,
    #[clap(short, long)]
    /// Packages to document
    packages: Vec<String>,
    #[clap(short, long)]
    /// Package file to document, can be either `.mel` or `.jeu` file.
    file: Option<String>,
    #[clap(long)]
    /// Path to look for packages.
    path: Vec<String>,
    #[clap(value_parser)]
    /// Output location to write documentation as mdBook, directory is created if it does not exists.
    output: String,
}

#[cfg(not(feature = "doc"))]
#[derive(clap::Args, Debug)]
/// [Not available in this release] Generates documentation
struct Doc {}

#[derive(Subcommand, Debug)]
enum Commands {
    Run(Run),
    Check(Check),
    Info(Info),
    New(New),
    Dist(Dist),
    #[clap(subcommand)]
    Jeu(Jeu),
    Doc(Doc),
}

/// Exits the process, wiping plaintext held from secrets before.
fn exit(code: i32) -> ! {
    melodium_common::executive::wipe_all();
    std::process::exit(code)
}

pub fn main() {
    #[cfg(windows)]
    let _ = colored::control::set_virtual_terminal(true);

    let cli = Cli::parse();

    // aws-lc-rs negotiates the hybrid post-quantum X25519MLKEM768 key exchange first,
    // falling back to classical groups with peers that do not offer it.
    #[cfg(any(feature = "network", feature = "distribution"))]
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    if let Some(file) = cli.file {
        let args = Run {
            path: Vec::new(),
            file: Some(file),
            prog_args: cli.file_args,
            force_entry: None,
            logs: None,
            debug: None,
            debug_level: None,
            api_report: false,
            api_report_disable_logs: false,
            api_report_disable_status: false,
            api_report_disable_metrics: false,
            parse_arguments: false,
            check_secrets: false,
        };

        run(args);
    } else if let Some(command) = cli.command {
        match command {
            Commands::Run(args) => run(args),
            Commands::Check(args) => check(args),
            Commands::Info(args) => info(args),
            #[cfg(feature = "fs")]
            Commands::New(args) => new(args),
            #[cfg(not(feature = "fs"))]
            Commands::New(_) => {}
            #[cfg(feature = "distribution")]
            Commands::Dist(args) => dist(args),
            #[cfg(not(feature = "distribution"))]
            Commands::Dist(_) => {}
            #[cfg(feature = "doc")]
            Commands::Doc(args) => doc(args),
            #[cfg(not(feature = "doc"))]
            Commands::Doc(_) => {}
            #[cfg(all(feature = "jeu", feature = "fs"))]
            Commands::Jeu(Jeu::Build(args)) => build_jeu(args),
            #[cfg(not(all(feature = "jeu", feature = "fs")))]
            Commands::Jeu(Jeu::Build(_)) => {}
            #[cfg(all(feature = "jeu", feature = "fs"))]
            Commands::Jeu(Jeu::Extract(args)) => extract_jeu(args),
            #[cfg(not(all(feature = "jeu", feature = "fs")))]
            Commands::Jeu(Jeu::Extract(_)) => {}
        }
    } else {
        eprintln!("{}: missing arguments", "error".bold().red());
        eprintln!(
            "{}: run `melodium --help` get commands",
            "info".bold().blue()
        );
        exit(1);
    }

    exit(0);
}

fn run(args: Run) {
    if let Ok((Some(identifier), collection)) = check_load(Check {
        all: false,
        file: args.file,
        path: args.path,
        force_entry: args.force_entry.clone(),
        prog_cmd: args.prog_args.first().cloned(),
    }) {
        let (entry_name, arguments) = if args
            .prog_args
            .first()
            .map(|arg| !arg.starts_with('-'))
            .unwrap_or(false)
        {
            let mut args = args.prog_args.clone();
            if args.first().is_some() {
                (Some(args.remove(0)), args)
            } else {
                (None, args)
            }
        } else {
            if args.force_entry.is_some() {
                (None, args.prog_args.clone())
            } else {
                (Some("main".to_string()), args.prog_args.clone())
            }
        };

        let treatment = if let Some(Entry::Treatment(tr)) = collection.get(&(&identifier).into()) {
            tr
        } else {
            eprintln!("{}: entrypoint must be a treatment", "failure".bold().red());
            exit(1);
        };

        let params = parse_args(
            entry_name.clone(),
            treatment,
            arguments,
            args.parse_arguments,
        );

        #[cfg(feature = "work-mel")]
        work_mel::metrics::set_enabled(!args.api_report_disable_metrics);

        let launch = smol::block_on(launch(
            collection,
            &identifier,
            params,
            args.logs,
            args.debug,
            args.debug_level.map(Into::into),
            args.api_report && !args.api_report_disable_logs,
            args.api_report && !args.api_report_disable_status,
            entry_name.map(|name| vec![format!("entrypoint={name}")]),
            args.check_secrets,
        ));
        if let Some(failure) = launch.failure() {
            eprintln!("{}: {failure}", "failure".bold().red());
        }
        launch
            .errors()
            .iter()
            .for_each(|err| eprintln!("{}: {err}", "error".bold().red()));
        if launch.is_failure() {
            exit(1);
        }
        if let Some(Some(interruption)) = launch.success() {
            exit(interruption.exit_code());
        }
    } else {
        exit(1);
    }
}

fn check(args: Check) {
    if let Ok(_) = check_load(args) {
        exit(0);
    } else {
        exit(1);
    }
}

fn check_load(args: Check) -> Result<(Option<Identifier>, Arc<Collection>), ()> {
    if args.all
        && (args
            .prog_cmd
            .as_ref()
            .filter(|arg| !arg.starts_with('-'))
            .is_some()
            || args.force_entry.is_some())
    {
        eprintln!(
            "{}: entrypoint is ignored when --all is activated",
            "warning".bold().yellow()
        );
    }

    let config = LoadingConfig {
        core_packages: Vec::new(),
        search_locations: args
            .path
            .iter()
            .map(|p| PathBuf::from(p))
            .collect::<Vec<_>>(),
        raw_elements: Vec::new(),
    };

    let file = args.file.as_ref().map(|f| PathBuf::from(f));

    let result = if args.all {
        match file {
            Some(file) => load_file_all_entrypoints(file, config),
            None => {
                // Short circuit
                let result = load_all(config);
                print_result(&result);
                return result
                    .as_result()
                    .map(|(_pkgs, collection)| (None, collection.clone()))
                    .map_err(|_| ());
            }
        }
    } else {
        match (
            args.prog_cmd.as_ref().filter(|arg| !arg.starts_with('-')),
            &args.force_entry,
            file,
        ) {
            (None, None, Some(file)) => load_file(file, "main", config),
            (Some(entrypoint), None, Some(file)) => load_file(file, entrypoint, config),
            (None, Some(identifier), Some(file)) => {
                let identifier = match Identifier::try_from(identifier) {
                    Ok(id) => id,
                    Err(str) => {
                        eprintln!(
                            "{}: '{str}' is not a valid identifier",
                            "error".bold().red()
                        );
                        return Err(());
                    }
                };
                load_file_force_entrypoint(file, &identifier, config)
            }
            (_, _, None) => {
                eprintln!("{}: file must be given", "error".bold().red());
                return Err(());
            }
            (Some(_), Some(_), _) => {
                eprintln!(
                    "{}: entrypoint cannot be specified and forced at same time",
                    "error".bold().red()
                );
                return Err(());
            }
        }
    };

    print_result(&result);

    result
        .into_result()
        .map(|(pkg, collection)| {
            (
                if !args.all {
                    pkg.entrypoints()
                        .get(
                            args.prog_cmd
                                .as_ref()
                                .filter(|arg| !arg.starts_with('-'))
                                .unwrap_or(&"main".to_string()),
                        )
                        .cloned()
                } else {
                    None
                },
                collection,
            )
        })
        .map_err(|_| ())
}

fn info(args: Info) {
    let mut loading_config = core_config();
    loading_config
        .search_locations
        .extend(args.path.into_iter().map(|p| p.into()));
    let result = load_file_all_entrypoints(args.name.into(), loading_config);

    print_result(&result);

    if let Some((pkg, collection)) = result.success() {
        let mut cmd = Command::new(pkg.name().to_string())
            .no_binary_name(true)
            .disable_help_subcommand(true)
            .before_long_help(format!("{}\nVersion {}", pkg.name(), pkg.version()))
            .version(pkg.version().to_string())
            .disable_version_flag(true);
        for (name, id) in pkg.entrypoints() {
            if let Some(Entry::Treatment(treatment)) = collection.get(&id.into()) {
                let sub_cmd = build_cmd(Some(name.clone()), treatment);
                cmd = cmd.subcommand(sub_cmd);
            }
        }
        let _ = cmd.print_long_help();
    } else {
        exit(1);
    }
}

#[cfg(feature = "fs")]
fn new(args: New) {
    use convert_case::{Case, Casing};
    use melodium_common::descriptor::Version;
    use std::str::FromStr;

    let program_version = match Version::parse(&args.version) {
        Ok(version) => version,
        Err(err) => {
            eprintln!("{}: {err}", "error".bold().red());
            exit(1);
        }
    };

    let path = match PathBuf::from_str(args.path.as_ref().unwrap_or(&args.name)) {
        Ok(path) => path,
        Err(err) => {
            eprintln!("{}: {err}", "error".bold().red());
            exit(1);
        }
    };

    let program_name = args.name.to_case(Case::Snake);

    if args.template == melodium::new::Template::Raw
        && path.extension().map(|ext| ext == "mel").unwrap_or(false)
    {
        // Standalone file
        let melodium_version = Version::parse(VERSION).unwrap();

        let contents = format!("#!/usr/bin/env melodium\n#! name = {program_name}\n#! version = {program_version}\n#! require = std:{}\n\ntreatment main()\n{{\n    \n}}\n\n",
        if melodium_version.pre.is_empty() {
            melodium_version.to_string()
        } else {
            format!("={melodium_version}")
        });

        if let Err(err) = std::fs::write(&path, contents) {
            eprintln!("{}: {err}", "error".bold().red());
            exit(1);
        }

        println!(
            "{}: program '{program_name}' created in standalone file '{path}'",
            "success".bold().green(),
            path = path.to_string_lossy()
        )
    } else {
        // Project tree
        let project_tree = melodium::new::template(args.template, &program_name, &program_version);

        match std::fs::create_dir_all(&path) {
            Ok(_) => {
                for (filename, content) in project_tree {
                    let mut full_path = path.clone();
                    full_path.push(filename);
                    if let Err(err) = std::fs::write(full_path, content) {
                        eprintln!("{}: {err}", "error".bold().red());
                        exit(1);
                    }
                }

                println!(
                    "{}: program '{program_name}' created in '{path}'",
                    "success".bold().green(),
                    path = path.to_string_lossy()
                )
            }
            Err(err) => {
                eprintln!("{}: {err}", "error".bold().red());
                exit(1);
            }
        }
    }
}

/// Gives a distribution key, from its argument, its file, or the `variable` environment variable.
#[cfg(feature = "distribution")]
fn dist_key(
    argument: Option<uuid::Uuid>,
    file: Option<PathBuf>,
    option: &str,
    variable: &str,
) -> Result<uuid::Uuid, String> {
    // Key contents are never quoted in errors.
    let parse = |text: &str, origin: &str| {
        uuid::Uuid::parse_str(text.trim()).map_err(|_| format!("{origin} is not a valid key"))
    };
    match (argument, file) {
        (Some(_), Some(_)) => Err(format!(
            "--{option} and --{option}-file cannot be given together"
        )),
        (Some(key), None) => {
            eprintln!(
                "{}: keys given as arguments can be read by other local users, prefer --{option}-file or {variable}",
                "warning".bold().yellow()
            );
            Ok(key)
        }
        (None, Some(file)) => match std::fs::read_to_string(&file) {
            Ok(content) => parse(&content, &format!("'{}'", file.display())),
            Err(err) => Err(format!("'{}': {err}", file.display())),
        },
        (None, None) => match std::env::var(variable) {
            Ok(content) => parse(&content, variable),
            Err(_) => Err(format!("no key given, use --{option}-file or {variable}")),
        },
    }
}

#[cfg(feature = "distribution")]
fn dist(args: Dist) {
    use async_channel::unbounded;
    use core::time::Duration;
    use melodium_common::descriptor::Version;
    use std::net::{Ipv4Addr, SocketAddr};

    let (recv_key, send_key) = match (
        dist_key(
            args.recv_key,
            args.recv_key_file.clone(),
            "recv-key",
            "MELODIUM_DIST_RECV_KEY",
        ),
        dist_key(
            args.send_key,
            args.send_key_file.clone(),
            "send-key",
            "MELODIUM_DIST_SEND_KEY",
        ),
    ) {
        (Ok(recv_key), Ok(send_key)) => (recv_key, send_key),
        (recv_key, send_key) => {
            for err in [recv_key.err(), send_key.err()].iter().flatten() {
                eprintln!("{}: {err}", "error".bold().red());
            }
            std::process::exit(1);
        }
    };

    // Plain TCP sends everything readable, authentication keys included.
    if args.disable_tls {
        let ip = args.ip.unwrap_or_else(|| Ipv4Addr::LOCALHOST.into());
        if !ip.is_loopback() && !args.allow_plain_tcp {
            eprintln!(
                "{}: TLS cannot be disabled on {ip}, as it is not a loopback address, unless --allow-plain-tcp is given",
                "error".bold().red()
            );
            std::process::exit(1);
        }
        eprintln!(
            "{}: TLS is disabled, everything is sent readable, authentication keys included",
            "warning".bold().yellow()
        );
    }

    let loader = melodium_loader::Loader::new(core_config());

    // Whether a distribution was actually launched: a `--wait` timeout with nobody
    // connecting, or a launch refused after a valid ask, is not a run, and must not
    // look like a successful one to whoever supervises the process.
    let distribution_launched;

    let mut monitoring = futures::stream::FuturesUnordered::new();

    let (logs_stdout_sender, logs_stdout_receiver) = unbounded();
    monitoring.push(smol::spawn(async move {
        crate::display_logs(logs_stdout_receiver).await
    }));
    let mut logs_senders = vec![logs_stdout_sender];

    args.logs.map(|path| {
        let (logs_write_sender, logs_write_receiver) = unbounded();
        logs_senders.push(logs_write_sender);
        monitoring.push(smol::spawn(async move {
            crate::write_logs(path, logs_write_receiver).await
        }));
    });

    let mut debug_senders = if let Some(path) = args.debug {
        let (debug_write_sender, debug_write_receiver) = unbounded();
        monitoring.push(smol::spawn(async move {
            crate::write_debug(path, debug_write_receiver).await
        }));
        vec![debug_write_sender]
    } else {
        Vec::new()
    };

    let program_dump_sender;
    let signal_launched;
    let signal_ended;
    work_mel::metrics::set_enabled(!args.api_report_disable_metrics);
    if args.api_report {
        let (
            given_program_dump_sender,
            logs_report_sender,
            debug_report_sender,
            full_join,
            status_reporting,
        ) = smol::block_on(crate::api_report(
            !args.api_report_disable_logs,
            !args.api_report_disable_status,
            work_mel::api::ModeRequest::Distribution,
            None,
        ));
        monitoring.push(full_join);
        logs_senders.push(logs_report_sender);
        debug_senders.push(debug_report_sender);
        program_dump_sender = Some(given_program_dump_sender);
        signal_launched = status_reporting.launched;
        signal_ended = status_reporting.ended;
    } else {
        program_dump_sender = None;
        signal_launched = None;
        signal_ended = None;
    }

    if args.localhost {
        match (args.disable_tls, args.certificate, args.key) {
            (false, None, None) => {
                distribution_launched =
                    smol::block_on(melodium_distribution::launch_listen_localcert(
                        SocketAddr::new(
                            args.ip.unwrap_or_else(|| Ipv4Addr::LOCALHOST.into()),
                            args.port,
                        ),
                        &Version::parse(melodium::VERSION).unwrap(),
                        recv_key,
                        send_key,
                        loader,
                        crate::secret_sources(),
                        args.wait.map(|secs| Duration::from_secs(secs)),
                        args.duration.map(|secs| Duration::from_secs(secs)),
                        logs_senders,
                        debug_senders,
                        args.debug_level.map(Into::into),
                        program_dump_sender,
                        signal_launched,
                        signal_ended,
                    ));
            }
            (false, Some(certificate), Some(key)) => {
                let cert_content = match std::fs::read(&certificate) {
                    Ok(cert) => cert,
                    Err(err) => {
                        eprintln!("{}: '{certificate}': {err}", "error".bold().red());
                        exit(1);
                    }
                };
                let key_content = match std::fs::read(&key) {
                    Ok(key) => key,
                    Err(err) => {
                        eprintln!("{}: '{key}': {err}", "error".bold().red());
                        exit(1);
                    }
                };
                distribution_launched = smol::block_on(melodium_distribution::launch_listen(
                    SocketAddr::new(
                        args.ip.unwrap_or_else(|| Ipv4Addr::LOCALHOST.into()),
                        args.port,
                    ),
                    &cert_content,
                    &key_content,
                    &Version::parse(melodium::VERSION).unwrap(),
                    recv_key,
                    send_key,
                    loader,
                    crate::secret_sources(),
                    args.wait.map(|secs| Duration::from_secs(secs)),
                    args.duration.map(|secs| Duration::from_secs(secs)),
                    logs_senders,
                    debug_senders,
                    args.debug_level.map(Into::into),
                    program_dump_sender,
                    signal_launched,
                    signal_ended,
                ));
            }
            (false, _, _) => {
                eprintln!(
                    "{}: certificate and key must be specified together",
                    "error".bold().red()
                );
                exit(1);
            }
            (true, None, None) => {
                distribution_launched =
                    smol::block_on(melodium_distribution::launch_listen_unsecure(
                        SocketAddr::new(
                            args.ip.unwrap_or_else(|| Ipv4Addr::LOCALHOST.into()),
                            args.port,
                        ),
                        &Version::parse(melodium::VERSION).unwrap(),
                        recv_key,
                        send_key,
                        loader,
                        crate::secret_sources(),
                        args.wait.map(|secs| Duration::from_secs(secs)),
                        args.duration.map(|secs| Duration::from_secs(secs)),
                        logs_senders,
                        debug_senders,
                        args.debug_level.map(Into::into),
                        program_dump_sender,
                        signal_launched,
                        signal_ended,
                    ));
            }
            (true, Some(_), Some(_)) | (true, None, Some(_)) | (true, Some(_), None) => {
                eprintln!(
                    "{}: unsecure mode or localhost certs or both certificate and key can be provided, but not all",
                    "error".bold().red()
                );
                exit(1);
            }
        }
    } else {
        match (args.disable_tls, args.ip, args.certificate, args.key) {
            (false, Some(ip), Some(certificate), Some(key)) => {
                let cert_content = match std::fs::read(&certificate) {
                    Ok(cert) => cert,
                    Err(err) => {
                        eprintln!("{}: '{certificate}': {err}", "error".bold().red());
                        exit(1);
                    }
                };
                let key_content = match std::fs::read(&key) {
                    Ok(key) => key,
                    Err(err) => {
                        eprintln!("{}: '{key}': {err}", "error".bold().red());
                        exit(1);
                    }
                };
                distribution_launched = smol::block_on(melodium_distribution::launch_listen(
                    SocketAddr::new(ip, args.port),
                    &cert_content,
                    &key_content,
                    &Version::parse(melodium::VERSION).unwrap(),
                    recv_key,
                    send_key,
                    loader,
                    crate::secret_sources(),
                    args.wait.map(|secs| Duration::from_secs(secs)),
                    args.duration.map(|secs| Duration::from_secs(secs)),
                    logs_senders,
                    debug_senders,
                    args.debug_level.map(Into::into),
                    program_dump_sender,
                    signal_launched,
                    signal_ended,
                ));
            }
            (false, _, _, _) => {
                eprintln!(
                    "{}: ip address to bind on, certificate, and key must be specified together",
                    "error".bold().red()
                );
                exit(1);
            }
            (true, Some(ip), None, None) => {
                distribution_launched =
                    smol::block_on(melodium_distribution::launch_listen_unsecure(
                        SocketAddr::new(ip, args.port),
                        &Version::parse(melodium::VERSION).unwrap(),
                        recv_key,
                        send_key,
                        loader,
                        crate::secret_sources(),
                        args.wait.map(|secs| Duration::from_secs(secs)),
                        args.duration.map(|secs| Duration::from_secs(secs)),
                        logs_senders,
                        debug_senders,
                        args.debug_level.map(Into::into),
                        program_dump_sender,
                        signal_launched,
                        signal_ended,
                    ));
            }
            (true, _, Some(_), Some(_)) | (true, _, Some(_), None) | (true, _, None, Some(_)) => {
                eprintln!(
                    "{}: certificate and key cannot be provided if unsecure mode enabled",
                    "error".bold().red()
                );
                exit(1);
            }
            (true, None, _, _) => {
                eprintln!(
                    "{}: ip address to bind on must be specified",
                    "error".bold().red()
                );
                exit(1);
            }
        }
    }

    // An interrupted node exits with the code of the signal, and one that reached its maximum
    // duration with 124, once its work is written out.
    let ending = melodium_engine::interruption::last_ending();

    smol::block_on(async move {
        use futures::StreamExt;
        // `monitoring` only drains once every logs/debug forwarding task (including
        // the API/S3 reporting join, when enabled) observes its channel close; that's
        // expected to happen shortly after the engine and distribution connection are
        // done. As a safety net against any of those tasks getting stuck, don't let it
        // hold this otherwise-finished process alive forever. Overridable through
        // `MELODIUM_DIST_MONITORING_TIMEOUT_SECS`, mainly so tests can exercise this
        // safety net without waiting a full minute.
        let monitoring_timeout = std::env::var("MELODIUM_DIST_MONITORING_TIMEOUT_SECS")
            .ok()
            .and_then(|value| value.parse().ok())
            .map(Duration::from_secs)
            .unwrap_or(Duration::from_secs(60));
        let completed = smol::future::or(
            async {
                while let Some(_) = monitoring.next().await {}
                true
            },
            async {
                smol::Timer::after(monitoring_timeout).await;
                false
            },
        )
        .await;
        if !completed {
            eprintln!(
                "{}: monitoring tasks did not complete in time, forcing exit",
                "warning".bold().yellow()
            );
            exit(ending.map(|ending| ending.exit_code()).unwrap_or(0));
        }
    });

    if let Some(ending) = ending {
        exit(ending.exit_code());
    }

    if !distribution_launched {
        eprintln!(
            "{}: no distribution was launched, see the logs for the reason",
            "error".bold().red()
        );
        exit(1);
    }
}

#[cfg(feature = "doc")]
fn doc(args: Doc) {
    let mut loading_config = core_config();
    loading_config.extend(LoadingConfig {
        core_packages: Vec::new(),
        search_locations: args.path.into_iter().map(|p| p.into()).collect(),
        raw_elements: Vec::new(),
    });

    let loader = melodium_loader::Loader::new(loading_config);
    let mut loading_result = LoadingResult::new_success(());
    let mut doc_packages = Vec::new();
    if let Some(file) = args.file {
        let path = file.into();
        match std::fs::read(&path) {
            Ok(data) => {
                if let Some(pkg) =
                    loading_result.merge_degrade_failure(loader.load_raw(Arc::new(data)))
                {
                    doc_packages.push(pkg.name().to_string())
                }
            }
            Err(err) => {
                loading_result = loading_result.and_degrade_failure(LoadingResult::new_failure(
                    melodium_common::descriptor::LoadingError::unreachable_file(
                        242,
                        path,
                        err.to_string(),
                    ),
                ))
            }
        }
    }
    for pkg in args.packages {
        if loading_result
            .merge_degrade_failure(loader.load_package(
                &melodium_common::descriptor::PackageRequirement {
                    package: pkg.clone(),
                    version_requirement:
                        melodium_common::descriptor::VersionReq::parse(">=0.0.0").unwrap(),
                },
            ))
            .is_some()
        {
            doc_packages.push(pkg);
        }
    }

    loading_result.merge_degrade_failure(loader.load_all());

    let subject = if doc_packages.is_empty() || args.full {
        melodium_doc::DocumentationSubject::All
    } else if doc_packages.len() > 1 {
        melodium_doc::DocumentationSubject::Multiple(doc_packages)
    } else {
        melodium_doc::DocumentationSubject::One(doc_packages.pop().unwrap_or_default())
    };

    print_result(&loading_result);

    let collection = loader.collection().clone();
    let documentation =
        melodium_doc::Documentation::new(PathBuf::from(&args.output), collection, subject);
    if let Err(err) = documentation.make_documentation() {
        eprintln!("{}: {err}", "error".bold().red());
        exit(1);
    } else {
        println!(
            "{}: documentation generated, run `mdbook build` in '{path}' to build publishable book",
            "success".bold().green(),
            path = args.output
        )
    }
}

fn build_cmd(displayed_name: Option<String>, treatment: &Arc<dyn Treatment>) -> Command {
    let mut cmd =
        Command::new(displayed_name.unwrap_or_else(|| treatment.identifier().to_string()))
            .no_binary_name(true)
            .about(treatment.documentation().to_string());

    for (name, param) in treatment.parameters() {
        let mut arg = Arg::new(name)
            .long(name)
            .action(ArgAction::Set)
            .help(param.described_type().to_string());
        if let Some(default) = param.default() {
            // A secret default is shown as its locator, which is what would be given instead.
            arg = arg.default_value(match default {
                Value::Secret(secret) => secret
                    .locator()
                    .map(str::to_string)
                    .unwrap_or_else(|| secret.to_string()),
                default => default.to_string(),
            });
        }
        cmd = cmd.arg(arg);
    }

    cmd
}

fn parse_args(
    displayed_name: Option<String>,
    treatment: &Arc<dyn Treatment>,
    arguments: Vec<String>,
    strict_syntax: bool,
) -> HashMap<String, Value> {
    let cmd = build_cmd(displayed_name, treatment);

    let matches = cmd.get_matches_from(arguments);

    let mut parsed = HashMap::new();
    for (name, param) in treatment.parameters() {
        if let Some(raw_value) = matches.get_one::<String>(name.as_str()) {
            if matches.value_source(name.as_str()) != Some(clap::parser::ValueSource::DefaultValue)
            {
                if strict_syntax {
                    let mut words = match get_words(raw_value) {
                        Ok(w) => w,
                        Err(_) => {
                            eprintln!(
                                "{}: argument '{name}' cannot be parsed",
                                "failure".bold().red()
                            );
                            exit(1);
                        }
                    };
                    words.push(melodium_lang::text::Word::default());

                    let value = match TextValue::build_from_first_item(
                        &mut words.windows(2),
                        &mut HashMap::new(),
                    ) {
                        Ok(v) => v,
                        Err(err) => {
                            eprintln!(
                                "{}: argument '{name}' cannot be parsed: {err}",
                                "failure".bold().red()
                            );
                            exit(1);
                        }
                    };

                    let decl_element = Arc::new(RwLock::new(NoneDeclarativeElement));
                    let value = match SemanticValue::new(decl_element.clone(), value) {
                        Status::Success { success, errors } => {
                            if !errors.is_empty() {
                                errors
                                    .iter()
                                    .for_each(|err| eprintln!("{}: {err}", "error".bold().red()));
                                exit(1);
                            }
                            success
                        }
                        Status::Failure { failure, errors } => {
                            eprintln!("{}: {failure}", "failure".bold().red());
                            errors
                                .iter()
                                .for_each(|err| eprintln!("{}: {err}", "error".bold().red()));
                            exit(1);
                        }
                    };

                    let datatype =
                        if let Some(dt) = param.described_type().to_datatype(&HashMap::new()) {
                            dt
                        } else {
                            eprintln!(
                        "{}: provided treatment have generics, it cannot be used as entrypoint",
                        "failure".bold().red()
                    );
                            exit(1);
                        };

                    let value = match value.read().unwrap().make_executive_value(&datatype) {
                        Status::Success { success, errors } => {
                            if !errors.is_empty() {
                                errors
                                    .iter()
                                    .for_each(|err| eprintln!("{}: {err}", "error".bold().red()));
                                exit(1);
                            }
                            success
                        }
                        Status::Failure { failure, errors } => {
                            eprintln!("{}: {failure}", "failure".bold().red());
                            errors
                                .iter()
                                .for_each(|err| eprintln!("{}: {err}", "error".bold().red()));
                            exit(1);
                        }
                    };

                    parsed.insert(name.clone(), value);
                } else {
                    let datatype =
                        if let Some(dt) = param.described_type().to_datatype(&HashMap::new()) {
                            dt
                        } else {
                            eprintln!(
                        "{}: provided treatment have generics, it cannot be used as entrypoint",
                        "failure".bold().red()
                    );
                            exit(1);
                        };

                    fn naive_parse(name: &str, dt: &DataType, value: &str) -> Value {
                        match dt {
                            melodium_common::descriptor::DataType::I8 => {
                                Value::I8(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::I16 => {
                                Value::I16(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::I32 => {
                                Value::I32(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::I64 => {
                                Value::I64(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::I128 => {
                                Value::I128(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::U8 => {
                                Value::U8(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::U16 => {
                                Value::U16(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::U32 => {
                                Value::U32(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::U64 => {
                                Value::U64(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::U128 => {
                                Value::U128(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::F32 => {
                                Value::F32(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::F64 => {
                                Value::F64(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::Bool => {
                                Value::Bool(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::Byte => {
                                Value::Byte(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::Char => {
                                Value::Char(match value.parse() {
                                    Ok(v) => v,
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                })
                            }
                            melodium_common::descriptor::DataType::String => {
                                Value::String(value.to_string())
                            }
                            melodium_common::descriptor::DataType::Option(dt) => {
                                if value.is_empty() || value == "_" {
                                    Value::Option(None)
                                } else {
                                    Value::Option(Some(Box::new(naive_parse(name, dt, value))))
                                }
                            }
                            melodium_common::descriptor::DataType::Secret(inner) => {
                                match melodium_common::executive::Secret::from_locator(
                                    value,
                                    inner.as_ref().clone(),
                                ) {
                                    Ok(secret) => Value::Secret(secret),
                                    Err(err) => {
                                        eprintln!(
                                            "{}: parameter '{name}' is type '{dt}': {err} ",
                                            "failure".bold().red()
                                        );
                                        exit(1);
                                    }
                                }
                            }
                            _ => {
                                eprintln!("{}: parameter '{name}' is type '{dt}', that cannot be set up without parsing, see --parse-arguments option", "failure".bold().red());
                                exit(1);
                            }
                        }
                    }

                    let value = naive_parse(param.name(), &datatype, raw_value);

                    parsed.insert(name.clone(), value);
                }
            }
        }
    }

    parsed
}

#[cfg(all(feature = "jeu", feature = "fs"))]
fn build_jeu(args: JeuBuild) {
    let input = PathBuf::from(args.package);
    let mut output = PathBuf::from(args.jeu_file);
    output.set_extension("jeu");
    let result = melodium_loader::build_jeu(&input, &output);

    print_result(&result);

    if result.is_failure() {
        exit(1);
    }
}

#[cfg(all(feature = "jeu", feature = "fs"))]
fn extract_jeu(args: JeuExtract) {
    let input = PathBuf::from(args.jeu_file);
    let output = PathBuf::from(args.output_location);

    if let Err(err) = melodium_loader::extract_jeu(&input, &output) {
        eprintln!("{}: {err}", "error".bold().red());
        exit(1);
    }
}

fn print_result<T>(result: &LoadingResult<T>) {
    let mut printed = HashSet::new();
    match result {
        Status::Success { success: _, errors } => {
            errors.iter().for_each(|err| {
                let err_msg = err.to_string();
                if printed.insert(err_msg.clone()) {
                    eprintln!("{}: {err_msg}", "error".bold().red())
                }
            });
        }
        Status::Failure { failure, errors } => {
            let failure_msg = failure.to_string();
            eprintln!("{}: {failure_msg}", "failure".bold().red());
            printed.insert(failure_msg);
            errors.iter().for_each(|err| {
                let err_msg = err.to_string();
                if printed.insert(err_msg.clone()) {
                    eprintln!("{}: {err_msg}", "error".bold().red())
                }
            });
        }
    }
}

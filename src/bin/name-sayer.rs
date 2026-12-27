#![allow(unused)]
use std::{io::IsTerminal, net::Ipv4Addr, time::Duration};

use clap::{ArgAction, Parser};
use color_eyre::eyre::{Report, Result};
use fern::colors::{Color, ColoredLevelConfig};
use foldhash::{HashMap, HashMapExt, HashSet, fast::RandomState};
use hickory_proto::rr::Name;
use indicatif::ProgressBar;
use iocore::{Path, env};
use name_sayer::{
    BlockedAddress,
    ConfigResolver,
    DNSServer,
    UPSTREAM_SERVERS,
    setup_logger,
    upstream_servers_to_ipv4_addr_vec,
};
use tokio::net::UdpSocket;

#[derive(Parser, Debug, Clone)]
#[command(author, version)]
pub struct Cli {
    #[arg(short, long, default_value = "53")]
    port: u16,

    #[arg(short = 'H', long, default_value = "0.0.0.0")]
    host: Ipv4Addr,

    #[arg(long)]
    dry_run: bool,

    #[arg(long, help = "use pretty TTY output like progress bars instead of just logging")]
    pretty: bool,

    #[arg(short = 'u', long)]
    upstream_servers: Vec<Ipv4Addr>,

    #[arg(short, long, default_value = "info")]
    log_level_max: log::LevelFilter,

    #[arg(short, long)]
    output_log_file: Option<Path>,

    #[arg(short, long)]
    blocklist_files: Vec<Path>,

    #[arg(long,
          short = 'B',
          help = "do not terminate resolving blocked names, leaves the dns-client hanging (not recommended)",
          action = ArgAction::SetTrue,
    )]
    block_non_terminate: bool,

    #[arg(short = 't',
          long,
          help = "resolve all blocked names to the ipv4 address designated in --block-terminate-ipv4",
          default_value_t = true,
          action = ArgAction::SetTrue,
    )]
    block_terminate: bool,

    #[arg(
        short = 'i',
        long,
        help = "an IP address to which all blocked names will resolve to",
        default_value = "23.50.77.69"
    )]
    block_terminate_ipv4: Ipv4Addr,
}
impl Cli {
    pub fn upstream_servers(&self) -> Vec<Ipv4Addr> {
        if self.upstream_servers.is_empty() {
            upstream_servers_to_ipv4_addr_vec(UPSTREAM_SERVERS.clone())
        } else {
            self.upstream_servers.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub struct Application {
    pub cli: Cli,
    pub server: DNSServer,
}

impl Default for Application {
    fn default() -> Self {
        Application::new().unwrap()
    }
}

impl Application {
    pub fn new() -> Result<Application> {
        let cli = Cli::parse();
        let upstream = ConfigResolver::load(cli.block_terminate_ipv4, cli.upstream_servers())?;
        let server = DNSServer::load(
            upstream,
            cli.block_terminate_ipv4,
            cli.upstream_servers(),
            cli.blocklist_files.clone(),
        )?;

        Ok(Application { cli, server })
    }

    pub async fn serve(&mut self) -> Result<()> {
        let port = self.cli.port;
        let host = self.cli.host;

        let addr = format!("{host}:{port}");
        let pool_blue = "\x1b[1;38;2;48;225;185m";
        if self.cli.dry_run {
            display_banner(format!("dns server would listen on {pool_blue}{addr}"));
        } else {
            display_banner(format!("dns server listening on {pool_blue}{addr}"));

            let socket = UdpSocket::bind(&addr).await?;
            let server = self.server.clone();

            server.start(socket).await?;
        }
        Ok(())
    }
}

pub fn display_banner<T: std::fmt::Display>(text: T) {
    let name = format!(
        r" _  _
| \| |__ _ _ __  ___
| .` / _` | '  \/ -_)
|_|\_\__,_|_|_|_\___|
"
    );
    let sayer = format!(
        r" ___
/ __| __ _ _  _ ___ _ _
\__ \/ _` | || / -_) '_|
|___/\__,_|\_, \___|_|
           |__/"
    );
    let pink = "\x1b[1;38;2;247;150;23m";
    let blue = "\x1b[1;38;2;213;224;75m";
    let light_blue = "\x1b[1;38;2;143;211;255m";
    let beg = format!("\x1b[2J\x1b[3J\x1b[H{pink}{name} {blue}{sayer}{light_blue}\n");
    let end = format!("\x1b[1;38;2;255;214;53m");
    println!("{beg}{end}");
}

#[tokio::main]
async fn main() -> std::result::Result<(), Report> {
    display_banner("DNS Server Running");
    let mut app = Application::new()?;
    app.server.blocking_ip = app.cli.block_terminate_ipv4;
    setup_logger(app.cli.log_level_max)?;
    if app.cli.blocklist_files.is_empty() {
        log::error!("no blocklist provided, name-sayer is running without blocking any domain");
    }
    let mut names = HashSet::<BlockedAddress>::with_hasher(RandomState::default());
    for file in app.cli.blocklist_files.clone() {
        if !app.cli.pretty {
            log::warn!("reading lines from blocklist {file}");
        }
        let lines = file.read_lines()?;
        let total = lines.len();
        let pb = if app.cli.pretty {
            ProgressBar::new(total.try_into().unwrap())
        } else {
            ProgressBar::hidden()
        };
        if !app.cli.pretty {
            log::warn!("total of {total} lines to process");
        } else {
            pb.set_message(format!("total of {total} lines to process"));
        }
        pb.set_message("processing lines");
        for (n, l) in lines.clone().into_iter().enumerate() {
            let n = n + 1;
            if !app.cli.pretty {
                log::warn!("processing line {n} of {total}");
            } else {
                pb.inc(1);
            }
            let addr = BlockedAddress::new(l.trim())?;
            if addr.is_empty() {
                continue;
            }
            names.insert(addr);
        }
        if !app.cli.pretty {
            log::warn!("finished reading lines from blocklist {file}");
        } else {
            pb.finish_with_message("done");
        }
    }
    app.server.upstream.map_fixed_record(
        Name::parse("gitea.langley", None)?.to_string(),
        "192.168.8.253".parse::<Ipv4Addr>()?,
    )?;
    app.server.upstream.add_blocked_address("hai8g.com")?;
    let bar = ProgressBar::new(names.len().try_into().unwrap());
    app.server.upstream.blocked_addresses.extend(names);
    bar.finish();
    app.serve().await?;
    Ok(())
}

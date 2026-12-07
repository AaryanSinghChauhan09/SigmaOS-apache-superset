#![forbid(unsafe_code)]
//! sigmaos-apache-superset — SigmaOS chart/datasource manager CLI
//! Backed by `sigmaos_apache_superset::SupersetManager`.
//! Chart definitions persist as JSON under `$XDG_STATE_HOME/sigmaos/apache-superset.json`.

use clap::{Parser, Subcommand, ValueEnum};
use sigmaos_apache_superset::{ChartType, SupersetChart, SupersetManager};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

#[derive(Parser)]
#[command(
    name = "sigmaos-apache-superset",
    about = "SigmaOS analytics chart manager"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum ChartKind {
    Bar,
    Line,
    Pie,
    Table,
    BigNumber,
}

impl From<ChartKind> for ChartType {
    fn from(k: ChartKind) -> Self {
        match k {
            ChartKind::Bar => ChartType::Bar,
            ChartKind::Line => ChartType::Line,
            ChartKind::Pie => ChartType::Pie,
            ChartKind::Table => ChartType::Table,
            ChartKind::BigNumber => ChartType::BigNumber,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// List all charts
    List,
    /// Add a chart
    Add {
        id: u32,
        title: String,
        #[arg(value_enum)]
        kind: ChartKind,
        datasource: String,
        query: String,
    },
    /// Show a chart by id
    Get { id: u32 },
    /// Filter charts by type
    Filter {
        #[arg(value_enum)]
        kind: ChartKind,
    },
    /// Chart count and state path
    Status,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/apache-superset.json")
}

fn load() -> Vec<SupersetChart> {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(c) = serde_json::from_str::<Vec<SupersetChart>>(&text) {
            return c;
        }
    }
    Vec::new()
}

fn save(charts: &[SupersetChart]) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(charts).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn manager(charts: Vec<SupersetChart>) -> SupersetManager {
    let mut mgr = SupersetManager::new();
    for c in charts {
        mgr.add_chart(c);
    }
    mgr
}

fn main() {
    let cli = Cli::parse();
    let mgr = manager(load());
    let result: Result<(), String> = (|| {
        match cli.cmd {
            Commands::List => {
                for c in mgr.list_charts() {
                    println!(
                        "id={} [{}] {} ds={} q={}",
                        c.id,
                        format!("{:?}", c.chart_type),
                        c.title,
                        c.datasource,
                        c.query
                    );
                }
                if mgr.list_charts().is_empty() {
                    println!("(no charts)");
                }
            }
            Commands::Add {
                id,
                title,
                kind,
                datasource,
                query,
            } => {
                let chart = SupersetChart::new(id, &title, kind.into(), &datasource, &query)
                    .map_err(|e| e.to_string())?;
                let mut mgr = mgr;
                mgr.add_chart(chart);
                save(mgr.list_charts())?;
                println!("added chart id={id} '{title}'");
            }
            Commands::Get { id } => match mgr.get_chart(id) {
                Ok(c) => println!(
                    "id={} type={:?} title={} datasource={} query={}",
                    c.id, c.chart_type, c.title, c.datasource, c.query
                ),
                Err(e) => return Err(e.to_string()),
            },
            Commands::Filter { kind } => {
                let t: ChartType = kind.into();
                for c in mgr.filter_by_type(&t) {
                    println!("id={} {} ds={}", c.id, c.title, c.datasource);
                }
            }
            Commands::Status => {
                println!("charts: {}", mgr.list_charts().len());
                println!("state: {}", state_path().display());
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("sigmaos-apache-superset: {e}");
        exit(1);
    }
}

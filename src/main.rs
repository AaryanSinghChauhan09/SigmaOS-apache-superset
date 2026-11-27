#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-apache-superset", about = "SigmaOS Apache Superset manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List }
fn main() { let _cli = Cli::parse(); println!("SigmaOS Apache Superset: no charts configured."); }

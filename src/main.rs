use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(version, about = "Reproduce Shen–Chen seasonal surge analysis")]
struct Cli {
    #[arg(long, default_value = "data/processed", global = true)]
    processed: PathBuf,
    #[arg(long, default_value = "results", global = true)]
    results: PathBuf,
    #[arg(long, default_value = "reference", global = true)]
    reference: PathBuf,
    #[arg(long, default_value = "docs/VERIFY.md", global = true)]
    report: PathBuf,
    #[arg(long,default_value_t=8,value_parser=clap::value_parser!(u8).range(1..=16),global=true)]
    threads: u8,
    /// Frozen live downloads, also used with a separate historical raw source.
    #[arg(long, default_value = "data/raw/live", global = true)]
    live_inputs: PathBuf,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Download public inputs (requires network); manifest-only is safe offline.
    Fetch {
        #[arg(long, default_value = "data/raw")]
        raw: PathBuf,
        #[arg(long)]
        manifest_only: bool,
    },
    /// Rebuild the compact snapshot from the downloaded or reference raw tree.
    Build {
        #[arg(long, default_value = "data/raw")]
        source: PathBuf,
    },
    /// Recompute all analysis outputs using only the processed snapshot.
    Analyze,
    /// Generate LaTeX tables from Rust analysis outputs.
    Tables,
    /// Generate monochrome SVG/PDF manuscript figures.
    Figures,
    /// Compare all reference quantities and write a detailed verification report.
    Verify,
    /// Build, analyze, render tables/figures and verify, in that order.
    All {
        #[arg(long, default_value = "data/raw")]
        source: PathBuf,
    },
}
fn main() -> Result<()> {
    let cli = Cli::parse();
    rayon::ThreadPoolBuilder::new()
        .num_threads(cli.threads as usize)
        .build_global()?;
    match cli.command {
        Command::Fetch { raw, manifest_only } => seasonal_surge::fetch::run(&raw, manifest_only)?,
        Command::Build { source } => {
            seasonal_surge::io::build(&source, &cli.live_inputs, &cli.processed)?;
        }
        Command::Analyze => {
            seasonal_surge::analysis::run(&cli.processed, &cli.results)?;
            seasonal_surge::paper_numbers::write_definitions(&cli.results)?;
        }
        Command::Tables => {
            // The tables print declared study constants, so write them before the tables.
            seasonal_surge::paper_numbers::write_definitions(&cli.results)?;
            seasonal_surge::tables::run(&cli.results)?;
        }
        Command::Figures => seasonal_surge::figures::run(&cli.processed, &cli.results)?,
        Command::Verify => verify(&cli)?,
        Command::All { ref source } => {
            seasonal_surge::io::build(source, &cli.live_inputs, &cli.processed)?;
            seasonal_surge::analysis::run(&cli.processed, &cli.results)?;
            seasonal_surge::paper_numbers::write_definitions(&cli.results)?;
            seasonal_surge::tables::run(&cli.results)?;
            seasonal_surge::figures::run(&cli.processed, &cli.results)?;
            verify(&cli)?;
        }
    }
    Ok(())
}
fn verify(cli: &Cli) -> Result<()> {
    seasonal_surge::paper_numbers::write_definitions(&cli.results)?;
    let paper = seasonal_surge::paper_numbers::run(
        &cli.results,
        &cli.report.with_file_name("PAPER_NUMBERS.md"),
    )?;
    let summary = seasonal_surge::verify::run(&cli.results, &cli.reference, &cli.report)?;
    println!("{}", serde_json::to_string_pretty(&summary)?);
    println!(
        "Paper check: {} differing occurrences, {} unavailable, {} ambiguous, out of {}.",
        paper["printed_differences"],
        paper["missing"],
        paper["provisional_links"],
        paper["occurrences"]
    );
    if summary["complete"] != true {
        bail!(
            "verification has unresolved quantities; see {}",
            cli.report.display()
        )
    }
    if paper["printed_differences"] != 0 || paper["missing"] != 0 || paper["provisional_links"] != 0
    {
        bail!("paper-number check has unresolved occurrences; see the PAPER_NUMBERS.md report")
    }
    Ok(())
}

use std::fs;
use std::path::PathBuf;

use clap::Parser;
use logo::error::Result;
use logo::graphics::SvgConfig;

#[derive(Debug, Parser)]
#[command(name = "logo", about = "Interpreter LOGO + SVG renderer")]
struct Cli {
    input: PathBuf,

    #[arg(short, long, default_value = "output.svg")]
    output: PathBuf,

    #[arg(long)]
    seed: Option<u64>,

    #[arg(long, default_value_t = 500.0)]
    width: f64,

    #[arg(long, default_value_t = 500.0)]
    height: f64,
}

fn run_cli() -> Result<()> {
    let cli = Cli::parse();
    let source = fs::read_to_string(&cli.input)?;
    let config = SvgConfig {
        width: cli.width,
        height: cli.height,
    };
    let result = logo::execute_full_with_seed(&source, cli.seed)?;
    for line in &result.output {
        println!("{line}");
    }
    let document = logo::graphics::to_document(&result.scene, &config);
    svg::save(&cli.output, &document)?;
    Ok(())
}

fn main() {
    if let Err(err) = run_cli() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

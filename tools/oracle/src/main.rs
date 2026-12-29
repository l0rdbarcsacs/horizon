//! GPU-assisted initialization only. The sampler, likelihood and posterior
//! serialization are shared with the unaccelerated CLI.
#![recursion_limit = "256"]

mod search;

use clap::Parser;
use horizon_radio::{model::Atlas, oracle::fit_with_start, Observation};
use std::{
    fs::File,
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(about = "Initialize physical MCMC with a Burn/WGPU neural likelihood search")]
struct Args {
    /// Calibrated complex visibilities in Horizon JSON, or - for stdin.
    #[arg(short, long)]
    input: PathBuf,
    /// Posterior JSON, or - for stdout.
    #[arg(short, long, default_value = "-")]
    output: PathBuf,
    /// Seed for the search and the four physical chains.
    #[arg(long, default_value_t = 42)]
    seed: u32,
    /// Retained draws per chain, excluding warmup.
    #[arg(long, default_value_t = 384, value_parser = clap::value_parser!(u32).range(128..=8192))]
    draws: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let stream = Path::new("-");
    let input: Box<dyn Read> = if args.input == stream {
        Box::new(io::stdin().lock())
    } else {
        if args.output != stream
            && args.output.try_exists()?
            && args.input.canonicalize()? == args.output.canonicalize()?
        {
            return Err("The posterior must not overwrite the input observation".into());
        }
        Box::new(File::open(&args.input)?)
    };
    const LIMIT: u64 = 1024 * 1024;
    let mut bytes = Vec::new();
    if input.take(LIMIT + 1).read_to_end(&mut bytes)? as u64 > LIMIT {
        return Err("Observation exceeds 1 MiB".into());
    }
    let obs: Observation = serde_json::from_slice(&bytes)?;
    obs.validate()?;
    let atlas = Atlas::new(include_bytes!("../../../crates/radio/data/kerr.bin"))?;
    let start = search::initialize(&obs, &atlas, args.seed)?;
    let posterior = fit_with_start(&obs, &atlas, args.seed, args.draws as usize, Some(start))?;

    let output: Box<dyn Write> = if args.output == stream {
        Box::new(io::stdout().lock())
    } else {
        Box::new(File::create(args.output)?)
    };
    let mut output = BufWriter::new(output);
    serde_json::to_writer(&mut output, &posterior)?;
    writeln!(output)?;
    output.flush()?;
    Ok(())
}

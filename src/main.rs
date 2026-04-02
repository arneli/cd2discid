use clap::Parser;
use discid::DiscId;

#[derive(Parser, Debug, Clone, PartialEq, Eq)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the disc
    #[clap(short = 'i', long)]
    input: std::path::PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arg = Args::parse();
    let path = arg.input;
    let disc = DiscId::read(path.to_str())?;

    println!("{}", disc.id());

    Ok(())
}

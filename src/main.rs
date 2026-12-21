use clap::Parser;

#[derive(Parser, Debug)]
struct Args {

    #[arg(short = 'L', default_value_t = 12)]
    length: usize,

    #[arg(short, long, action = clap::ArgAction::SetFalse)]
    symbols: bool,

    #[arg(short, long, action = clap::ArgAction::SetFalse)]
    lowercase: bool,

    #[arg(short, long, action = clap::ArgAction::SetFalse)]
    uppercase: bool,
}

fn main() {

    let args = Args::parse();

    println!("{:#?}", args);
}
use clap::Parser;
use rand::Rng;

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

let mut counter = 0;
const symbols: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";
const lowercase: &str = "abcdefghijklmnoqrstuvwxyz";
const uppercase: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
password = Vec<str>

    let args = Args::parse();

    println!("{:#?}", args); //remove 

    let mut rng = rand::rng();


    while counter <= args.length {
    let mut number = rng.random_range(0..9);
    
    password.push(number);

    }

    println!("{:?}", numbers)

    
}


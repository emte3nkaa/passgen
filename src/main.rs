use clap::Parser;
use rand::seq::IteratorRandom;

#[derive(Parser, Debug)]
struct Args {

    #[arg(short = 'L', default_value_t = 12)]
    length: usize,

    #[arg(short, long, action = clap::ArgAction::SetFalse)] //4
    symbols: bool,

    #[arg(short, long, action = clap::ArgAction::SetFalse)] //2
    lowercase: bool,

    #[arg(short, long, action = clap::ArgAction::SetFalse)] //1
    uppercase: bool,
}

fn main() {


const SYMBOLS: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS: &str = "0123456789";
let args = Args::parse();


let contents =
    (args.symbols as u8 * 4) |
    (args.lowercase as u8 * 2) |
    (args.uppercase as u8);

let mut charset = String::new();

match contents {
	7 => {
		charset.push_str(SYMBOLS);
		charset.push_str(UPPERCASE);
		charset.push_str(LOWERCASE);
		charset.push_str(NUMBERS);
	},
	6 => {
		charset.push_str(SYMBOLS);
		charset.push_str(LOWERCASE);
		charset.push_str(NUMBERS);
	},
	5 => {
		charset.push_str(SYMBOLS);
		charset.push_str(UPPERCASE);
		charset.push_str(NUMBERS);
	},
	4 => {
		charset.push_str(SYMBOLS);
		charset.push_str(NUMBERS);
	},
	3 => {
		charset.push_str(UPPERCASE);
		charset.push_str(LOWERCASE);
		charset.push_str(NUMBERS);
	},
	2 => {
		charset.push_str(LOWERCASE);
		charset.push_str(NUMBERS);
	},
	1 => {
		charset.push_str(UPPERCASE);
		charset.push_str(NUMBERS);
	},
	0 => {
		charset.push_str(NUMBERS);
	},
	_ => unreachable!(),
}

let mut counter = 0;
let mut password = String::new();
let mut rng = rand::rng();

while counter < args.length {
    
    password.push(charset.chars().choose(&mut rng).unwrap());
    
    counter += 1;
        
}

println!("{}", password);

   

    
}


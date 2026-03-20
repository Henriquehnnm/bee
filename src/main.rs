mod cli;
mod formater;
mod humanizer;
mod reader;

use crate::{formater::print_stats, reader::read_mem};
use cli::{Args, Parser};

fn main() {
    let args: Args = Args::parse();

    if args.raw {
        println!("Dev Test: Bytes")
    } else {
        match read_mem() {
            Ok(info) => print_stats(info),
            Err(e) => eprint!("ERROR: {}", e),
        }
    }
}

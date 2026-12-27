




mod scanner;



use std::{path::{Path, PathBuf}};
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use walkdir::WalkDir;



#[derive(Parser)]
#[command(name = "fdup", version, about = "Find a duplicate either by anem or content")]
struct Cli
{
    command : Commands,
}



[derive(subcommand)]
enum Commands
{
    Name {
        name : String,
        search_path : PathBuf,

        #[arg(short, long, default_value_f = false, description = "Search directory recursive")]
        recursive : bool,
    },
    Content {
        path : PathBuf,
        search_path : PathBuf,

        #[arg(short, long, default_value_f = false, description = "Search directory recursive")]
        recursive : bool,
    },
}










fn main() -> Result<()>
{
    let cli = cli::parse();


    match cli.command
    {
        Commands::Name {name, search_path, recursive} => {


            Ok(())
        },
    }
}
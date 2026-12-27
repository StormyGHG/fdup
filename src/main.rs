



mod scanner;




use std::{path::PathBuf, io};
use clap::{Parser, Subcommand};





#[derive(Parser)]
#[command(name = "fdup", version, about = "Find a duplicate either by name or content")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}




#[derive(Subcommand)]
enum Commands {
    Name {
        name: String,
        search_path: PathBuf,

        #[arg(short, long, default_value_t = false, help = "Search directory recursively")]
        recursive: bool,
    },



    Content {
        path: PathBuf,
        search_path: PathBuf,

        #[arg(short, long, default_value_t = false, help = "Search directory recursively")]
        recursive: bool,
    },
}







fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Name { name, search_path, recursive } => {
            let hits : Vec<PathBuf> = scanner::search_for_name(&search_path, &name, recursive);

            println!("\n{} Duplicates found: ", hits.len());
            for hit in hits
            {
                println!("{}", hit.display());
            }

            Ok(())
        },

        Commands::Content { .. } => {

            Ok(())
        },
    }
}

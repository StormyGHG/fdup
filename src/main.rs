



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

        Commands::Content { path, search_path, recursive } => {
            // Get the hash of the specified file
            let hash = match scanner::get_hash(&path) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("Error reading file hash: {}", e);
                    std::process::exit(1);
                }
            };

            // Get the size of the specified file for filtering
            let size = match scanner::get_size(&path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Error reading file size: {}", e);
                    std::process::exit(1);
                }
            };

            // Search for files with matching content hash and size
            let hits = scanner::search_content(&search_path, recursive, size, &hash)?;

            println!("\n{} Duplicates found: ", hits.len());
            for hit in hits
            {
                println!("{}", hit.display());
            }

            Ok(())
        },
    }
}

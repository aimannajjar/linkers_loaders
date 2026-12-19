use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use linker::Linker;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    library: Option<Vec<PathBuf>>,

    #[arg(required = true)]
    input: Vec<PathBuf>,
}

fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();
    let mut linker = Linker::new();

    for input in args.input {
        linker = linker.add_object(input);
    }

    if let Some(libraries) = args.library {
        for library in libraries {
            linker = linker.add_library(library)
        }
    }

    // Currently outputs merged section and symbols tables and return LinkedObject instance
    linker.link()?;


    // To take this further, remaining is:
    //  Ch7. Handle relocations
    //  Ch8. Relocation entries for GOT distance
    //  ~Ch9. I would skip statically-linked shared libraries as it's obsolete~
    //  Ch10. Link shared libraries in the output
    Ok(())
}

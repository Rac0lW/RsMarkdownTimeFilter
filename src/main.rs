use std::{
    fs::File,
    io,
    os::windows::fs,
    path::{self, Path},
    time::SystemTime,
};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = String::from("."))]
    path: String,
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();

    println!("Detecting the path: {}!", args.path);

    for entry in std::fs::read_dir(std::path::PathBuf::from(args.path))? {
        let e = entry?;
        println!("{:?}", e.path());

        let attr = std::fs::symlink_metadata(e.path())?;
        let time = attr.created()?;
        println!("{:?}", time.duration_since(SystemTime::UNIX_EPOCH))
    }

    Ok(())
}

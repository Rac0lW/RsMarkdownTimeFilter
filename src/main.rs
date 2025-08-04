use std::error::Error;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = String::from("."))]
    path: String,

    #[arg(short, long)]
    delete_orginal: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    println!("Detecting the path: {}!", args.path);

    for entry in std::fs::read_dir(std::path::PathBuf::from(args.path))? {
        let e = entry?;
        println!("{:?}", e.path().as_path());

        if e.path().as_path().to_string_lossy().ends_with("md") {
            println!("Processing the .md File... {}", e.file_name().display());
            let attr = std::fs::symlink_metadata(e.path())?;
            let time = attr.created()?;
            if let Ok(time_now) = time.duration_since(std::time::SystemTime::UNIX_EPOCH) {
                if let Some(date_time) =
                    chrono::DateTime::from_timestamp_millis(time_now.as_millis() as i64)
                {
                    let current_day = date_time.format("%d_%m_%y").to_string();
                    println!("{}", current_day);

                    let _ = std::fs::create_dir(std::path::PathBuf::from(current_day.clone()));

                    let _ = std::fs::copy(
                        e.path(),
                        std::path::PathBuf::from(
                            r".\\".to_string()
                                + current_day.as_ref()
                                + r".\\"
                                + e.file_name().to_str().unwrap_or("invalid_name.md"),
                        ),
                    );

                    if args.delete_orginal {
                        let _ = std::fs::remove_file(e.path());
                    }
                }
            }
        }
    }

    Ok(())
}

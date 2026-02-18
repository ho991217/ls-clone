use std::env;
use std::fs;

fn main() {
    let argv = env::args().collect::<Vec<String>>();

    let path = argv.get(1).map(|s| s.as_str()).unwrap_or(".");

    let files = match fs::read_dir(path) {
        Ok(dir) => dir,
        Err(_) => {
            println!("readdir error");
            return;
        }
    };

    for file in files {
        let entry = file.expect("file read");
        let metadata = entry.metadata().expect("cannot read metadata");
        let (file_type, byte) = {
            let byte = metadata.len();
            if metadata.is_dir() {
                ('D', byte)
            } else if metadata.is_file() {
                ('F', byte)
            } else {
                ('U', byte)
            }
        };

        let file_name = entry.file_name();
        println!("[{}] {} ({} bytes)", file_type, file_name.display(), byte);
    }
}

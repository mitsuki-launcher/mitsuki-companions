// basically catgirl's work. she's op at this this is just a copycat
#![windows_subsystem = "windows"]

use std::env;
use std::process::{self, Command};

use win::mapping::Mapping;

const DEFAULT_SIZE: usize = 0x800;

fn main() {
    let mut args = env::args_os().skip(1);
    let Some(program) = args.next() else {
        eprintln!("usage: shmwrap <program> [args...]");
        process::exit(2);
    };

    let mapping = match env::var("SHMWRAP_NAME") {
        Ok(name) => {
            let size = env::var("SHMWRAP_SIZE")
                .ok()
                .and_then(|size| size.parse().ok())
                .unwrap_or(DEFAULT_SIZE);
            let data = env::var("SHMWRAP_DATA").unwrap_or_default();
            match Mapping::create(&name, size, data.as_bytes()) {
                Ok(mapping) => Some(mapping),
                Err(e) => {
                    eprintln!("shmwrap: {name}: {e:#}");
                    process::exit(1);
                }
            }
        }
        Err(_) => None,
    };

    let mut command = Command::new(program);
    command.args(args);
    if let Some(cwd) = env::var_os("SHMWRAP_CWD") {
        command.current_dir(cwd);
    }
    let code = match command.status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => {
            eprintln!("shmwrap: could not start the program: {e}");
            1
        }
    };
    drop(mapping);
    process::exit(code);
}

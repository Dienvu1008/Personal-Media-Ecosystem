//! Uninstall step for Phase 01 (task 25.K.1).
//! Usage: `pme_remove_sandbox [--profile NAME] [library folder]...` (default profile: the product's).
//! Removes the parser sandbox of each library and the AppContainer profile. Close the application
//! first. Libraries, Catalogs, Originals and source files are not touched.

#[cfg(any(windows, target_os = "linux"))]
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut profile = pme_import::CONTAINER_NAME.to_string();
    if args.first().map(String::as_str) == Some("--profile") && args.len() >= 2 {
        profile = args[1].clone();
        args.drain(0..2);
    }
    let libraries: Vec<std::path::PathBuf> = args.into_iter().map(Into::into).collect();
    match pme_import::remove_sandbox(&libraries, &profile) {
        Ok(r) => {
            for l in &r.folders_removed {
                println!("removed sandbox folder of {}", l.display());
            }
            for l in &r.folders_absent {
                println!("no sandbox folder in {}", l.display());
            }
            println!(
                "AppContainer profile {}: {}",
                profile,
                if r.profile_removed {
                    "removed"
                } else {
                    "not present"
                }
            );
        }
        Err(e) => {
            eprintln!("nothing more was removed: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn main() {}

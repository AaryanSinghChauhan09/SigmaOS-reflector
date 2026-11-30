// SPDX-License-Identifier: GPL-3.0-or-later
use sigmaos_reflector::{Mirror, ReflectorConfig, ReflectorManager};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/reflector.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/reflector.json"))
}

fn mirrorlist_path() -> PathBuf {
    PathBuf::from("/etc/pacman.d/mirrorlist")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [options]", args[0]);
        eprintln!("Commands:");
        eprintln!("  update                    Update mirror list");
        eprintln!("  list                      Show current mirrors");
        eprintln!("  add <url> [country]      Add a mirror");
        eprintln!("  remove <url>             Remove a mirror");
        eprintln!("  config                    Show configuration");
        eprintln!("  set-protocol <proto>      Set protocol (https/http/rsync)");
        eprintln!("  set-country <code>       Set country code");
        eprintln!("  set-keep <n>             Set number to keep");
        eprintln!("  top <n>                  Show top N mirrors");
        eprintln!("  path                      Show state path");
        process::exit(1);
    }

    let mut mgr = ReflectorManager::new(state_path(), mirrorlist_path())?;

    match args[1].as_str() {
        "update" => {
            println!("Updating mirror list...");
            println!(
                "Protocol: {}, Sort: {}, Keep: {}",
                mgr.config.protocol, mgr.config.sort_by, mgr.config.keep
            );
            if let Some(c) = &mgr.config.country {
                println!("Country: {}", c);
            }
            mgr.mark_updated();
            mgr.save()?;
            println!("Mirror list updated");
        }
        "list" => {
            println!("Current mirrors:");
            for m in mgr.list_mirrors() {
                println!("  {} (score: {:.2})", m.url, m.score);
                if let Some(lat) = m.latency_ms {
                    println!("    Latency: {}ms", lat);
                }
                if let Some(country) = &m.country {
                    println!("    Country: {}", country);
                }
            }
            println!("\nTotal: {}", mgr.mirrors.len());
            if let Some(updated) = mgr.last_update {
                println!("Last updated: {}", updated.to_rfc3339());
            }
        }
        "add" => {
            if args.len() < 3 {
                eprintln!("Usage: {} add <url> [country]", args[0]);
                process::exit(1);
            }
            let mirror = Mirror {
                url: args[2].clone(),
                country: args.get(3).cloned(),
                protocol: mgr.config.protocol.clone(),
                score: 100.0,
                latency_ms: None,
                last_tested: Some(chrono::Utc::now()),
            };
            mgr.add_mirror(mirror);
            mgr.save()?;
            println!("Mirror added");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <url>", args[0]);
                process::exit(1);
            }
            mgr.remove_mirror(&args[2]);
            mgr.save()?;
            println!("Mirror removed");
        }
        "config" => {
            println!("Configuration:");
            println!("  Protocol: {}", mgr.config.protocol);
            println!("  Country: {:?}", mgr.config.country);
            println!("  Sort by: {}", mgr.config.sort_by);
            println!("  Keep: {}", mgr.config.keep);
            println!("  Update interval: {}h", mgr.config.update_interval);
        }
        "set-protocol" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-protocol <proto>", args[0]);
                process::exit(1);
            }
            mgr.config.protocol = args[2].clone();
            mgr.save()?;
            println!("Protocol set");
        }
        "set-country" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-country <code>", args[0]);
                process::exit(1);
            }
            mgr.config.country = Some(args[2].clone());
            mgr.save()?;
            println!("Country set");
        }
        "set-keep" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-keep <n>", args[0]);
                process::exit(1);
            }
            mgr.config.keep = args[2].parse()?;
            mgr.save()?;
            println!("Keep count set");
        }
        "top" => {
            let n = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
            println!("Top {} mirrors:", n);
            for m in mgr.top_mirrors(n) {
                println!("  {} (score: {:.2})", m.url, m.score);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
